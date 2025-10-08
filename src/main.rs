use anyhow::{Context, Result};
use russh::server::{self, Auth, Msg, Server, Session};
use russh::*;
use std::path::Path;
use std::sync::Arc;
use textwrap;
use tokio::fs;

#[derive(Clone, Debug)]
struct BlogPost {
    title: String,
    date: String,
    content: String,
}

impl BlogPost {
    fn from_file(filename: &str, content: &str) -> Result<Self> {
        let mut title = String::new();
        let mut date = String::new();
        let mut post_content = String::new();
        let mut in_frontmatter = false;
        let mut past_frontmatter = false;

        for line in content.lines() {
            if line.trim() == "---" {
                if !past_frontmatter {
                    in_frontmatter = !in_frontmatter;
                    if !in_frontmatter {
                        past_frontmatter = true;
                    }
                }
                continue;
            }

            if in_frontmatter {
                if let Some((key, value)) = line.split_once(':') {
                    match key.trim() {
                        "title" => title = value.trim().to_string(),
                        "date" => date = value.trim().to_string(),
                        _ => {}
                    }
                }
            } else if past_frontmatter {
                post_content.push_str(line);
                post_content.push('\n');
            }
        }

        // Fallback: extract date from filename if not in frontmatter
        if date.is_empty() {
            if let Some(date_part) = filename.split('-').take(3).collect::<Vec<_>>().get(0..3) {
                if date_part.len() == 3 {
                    date = format!("{}-{}-{}", date_part[0], date_part[1], date_part[2]);
                }
            }
        }

        Ok(BlogPost {
            title,
            date,
            content: post_content.trim().to_string(),
        })
    }
}

#[derive(Clone)]
struct AppServer {
    posts: Arc<Vec<BlogPost>>,
}

impl server::Server for AppServer {
    type Handler = AppHandler;

    fn new_client(&mut self, peer_addr: Option<std::net::SocketAddr>) -> AppHandler {
        if let Some(addr) = peer_addr {
            println!("🔌 New connection from: {}", addr);
        } else {
            println!("🔌 New connection from: unknown");
        }

        AppHandler {
            username: String::new(),
            client_addr: peer_addr,
            posts: Arc::clone(&self.posts),
        }
    }
}

struct AppHandler {
    username: String,
    client_addr: Option<std::net::SocketAddr>,
    posts: Arc<Vec<BlogPost>>,
}

impl AppHandler {
    /// Validates and sanitizes username to prevent injection attacks and memory issues
    /// - Limits length to 64 characters
    /// - Strips ANSI escape sequences and control characters
    /// - Allows only alphanumeric, spaces, underscores, hyphens, and dots
    fn sanitize_username(username: &str) -> String {
        const MAX_USERNAME_LEN: usize = 64;

        // Truncate to max length
        let truncated = username.chars().take(MAX_USERNAME_LEN).collect::<String>();

        // Remove ANSI escape sequences and control characters
        // Keep only safe printable characters
        truncated
            .chars()
            .filter(|c| {
                c.is_alphanumeric()
                || *c == ' '
                || *c == '_'
                || *c == '-'
                || *c == '.'
            })
            .collect()
    }

    fn render_home(&self) -> String {
        let mut output = format!(
            "\x1b[2J\x1b[H\
             \r\n\x1b[1;36m╔════════════════════════════════════════════════════════════╗\x1b[0m\r\n\
             \x1b[1;36m║\x1b[0m            \x1b[1;33m📚 Welcome to TALNET's Blog! 📚\x1b[0m                 \x1b[1;36m║\x1b[0m\r\n\
             \x1b[1;36m╚════════════════════════════════════════════════════════════╝\x1b[0m\r\n\
             \r\n\
             \x1b[1;32mHello, {}!\x1b[0m\r\n\
             \r\n\
             \x1b[90mTech enthusiast • SRE • Master Procrastinator\x1b[0m\r\n\
             \r\n\
             \x1b[1;37m🐦 Twitter:\x1b[0m  @talnetd\r\n\
             \x1b[1;37m🐙 GitHub:\x1b[0m   github.com/talnetd\r\n\
             \x1b[1;37m📧 Email:\x1b[0m    tinaunglin@linux.com\r\n\
             \r\n\
             \x1b[1;35m════════════════════ Blog Posts ════════════════════\x1b[0m\r\n\
             \r\n",
            self.username
        );

        // Display blog post list
        for (idx, post) in self.posts.iter().enumerate() {
            output.push_str(&format!(
                "  \x1b[1;34m[{}]\x1b[0m \x1b[1m{}\x1b[0m\r\n\
                 \x1b[90m      📅 {}\x1b[0m\r\n\
                 \r\n",
                idx + 1,
                post.title,
                post.date
            ));
        }

        output.push_str(&format!(
            "\r\n\
             \x1b[1;36m════════════════════════════════════════════════════════════\x1b[0m\r\n\
             \r\n\
             \x1b[1;33mNavigation:\x1b[0m\r\n\
             • Press \x1b[1m1-{}\x1b[0m to read a post\r\n\
             • Press \x1b[1mq\x1b[0m to quit\r\n\
             \r\n\
             \x1b[90m>\x1b[0m ",
            self.posts.len()
        ));

        output
    }

    fn render_post(&self, post_idx: usize) -> String {
        if post_idx >= self.posts.len() {
            return self.render_home();
        }

        let post = &self.posts[post_idx];

        // Wrap text to 70 characters width
        let wrapped_content = post.content
            .split("\n\n")  // Split by paragraphs
            .map(|para| {
                if para.trim().is_empty() {
                    String::from("\r\n")
                } else {
                    textwrap::fill(para, 70)
                }
            })
            .collect::<Vec<_>>()
            .join("\r\n\r\n");

        format!(
            "\x1b[2J\x1b[H\
             \r\n\x1b[1;36m╔════════════════════════════════════════════════════════╗\x1b[0m\r\n\
             \x1b[1;36m║\x1b[0m      \x1b[1;33m📚 TALNET's Blog - Article View 📚\x1b[0m                \x1b[1;36m║\x1b[0m\r\n\
             \x1b[1;36m╚════════════════════════════════════════════════════════╝\x1b[0m\r\n\
             \r\n\
             \x1b[1;34m{}\x1b[0m\r\n\
             \x1b[90m📅 Published on {}\x1b[0m\r\n\
             \r\n\
             \x1b[2m─────────────────────────────────────────────────────────────\x1b[0m\r\n\
             \r\n\
             {}\r\n\
             \r\n\
             \x1b[2m─────────────────────────────────────────────────────────────\x1b[0m\r\n\
             \r\n\
             \x1b[1;33mNavigation:\x1b[0m\r\n\
             • Press \x1b[1mb\x1b[0m to go back to home\r\n\
             • Press \x1b[1mq\x1b[0m to quit\r\n\
             \r\n\
             \x1b[90m>\x1b[0m ",
            post.title,
            post.date,
            wrapped_content
                .lines()
                .map(|line| format!("{}", line))
                .collect::<Vec<_>>()
                .join("\r\n")
        )
    }
}

impl server::Handler for AppHandler {
    type Error = anyhow::Error;

    async fn auth_none(&mut self, user: &str) -> Result<Auth, Self::Error> {
        self.username = Self::sanitize_username(user);
        let addr_str = self
            .client_addr
            .map(|a| a.to_string())
            .unwrap_or_else(|| "unknown".to_string());
        println!("👤 User '{}' authenticated from {}", self.username, addr_str);
        Ok(Auth::Accept)
    }

    async fn auth_password(&mut self, user: &str, _password: &str) -> Result<Auth, Self::Error> {
        self.username = Self::sanitize_username(user);
        Ok(Auth::Accept)
    }

    async fn auth_publickey(
        &mut self,
        user: &str,
        _key: &keys::PublicKey,
    ) -> Result<Auth, Self::Error> {
        self.username = Self::sanitize_username(user);
        Ok(Auth::Accept)
    }

    async fn channel_open_session(
        &mut self,
        channel: Channel<Msg>,
        session: &mut Session,
    ) -> Result<bool, Self::Error> {
        let handle = session.handle();

        // Request PTY for interactive mode
        let _ = handle
            .data(
                channel.id(),
                CryptoVec::from_slice(self.render_home().as_bytes()),
            )
            .await;

        Ok(true)
    }

    async fn pty_request(
        &mut self,
        _channel: ChannelId,
        _term: &str,
        _col_width: u32,
        _row_height: u32,
        _pix_width: u32,
        _pix_height: u32,
        _modes: &[(russh::Pty, u32)],
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    async fn shell_request(
        &mut self,
        channel: ChannelId,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        let handle = session.handle();

        // Show home page
        let _ = handle
            .data(
                channel,
                CryptoVec::from_slice(self.render_home().as_bytes()),
            )
            .await;

        Ok(())
    }

    async fn data(
        &mut self,
        channel: ChannelId,
        data: &[u8],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        let handle = session.handle();

        // Handle user input
        if let Some(&byte) = data.first() {
            match byte {
                b'q' | b'Q' => {
                    // Quit
                    let goodbye =
                        "\r\n\r\n\x1b[1;32mThanks for visiting! Come back soon! 👋\x1b[0m\r\n\r\n";
                    let _ = handle
                        .data(channel, CryptoVec::from_slice(goodbye.as_bytes()))
                        .await;
                    let _ = handle.eof(channel).await;
                    let _ = handle.close(channel).await;
                }
                b'1'..=b'9' => {
                    // Navigate to post
                    let post_idx = (byte - b'1') as usize;
                    if post_idx < self.posts.len() {
                        let _ = handle
                            .data(
                                channel,
                                CryptoVec::from_slice(self.render_post(post_idx).as_bytes()),
                            )
                            .await;
                    } else {
                        let _ = handle
                            .data(
                                channel,
                                CryptoVec::from_slice(self.render_home().as_bytes()),
                            )
                            .await;
                    }
                }
                b'b' | b'B' | b'h' | b'H' => {
                    // Back to home
                    let _ = handle
                        .data(
                            channel,
                            CryptoVec::from_slice(self.render_home().as_bytes()),
                        )
                        .await;
                }
                b'\r' | b'\n' => {
                    // Ignore enter key
                }
                _ => {
                    // Echo back the prompt
                    let _ = handle
                        .data(channel, CryptoVec::from_slice(b"\r\n\x1b[90m>\x1b[0m "))
                        .await;
                }
            }
        }

        Ok(())
    }
}

async fn load_posts() -> Result<Vec<BlogPost>> {
    let posts_dir = Path::new("posts");

    if !posts_dir.exists() {
        println!("⚠️  Posts directory not found, creating it...");
        fs::create_dir(posts_dir).await?;
        return Ok(Vec::new());
    }

    let mut posts = Vec::new();
    let mut entries = fs::read_dir(posts_dir).await?;

    while let Some(entry) = entries.next_entry().await? {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("md") {
            let filename = path.file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();

            let content = fs::read_to_string(&path).await
                .context(format!("Failed to read {}", path.display()))?;

            match BlogPost::from_file(&filename, &content) {
                Ok(post) => {
                    println!("📄 Loaded post: {}", post.title);
                    posts.push(post);
                }
                Err(e) => {
                    println!("⚠️  Failed to parse {}: {}", filename, e);
                }
            }
        }
    }

    // Sort posts by date (newest first)
    posts.sort_by(|a, b| b.date.cmp(&a.date));

    println!("✅ Loaded {} blog post(s)", posts.len());
    Ok(posts)
}

async fn load_or_generate_host_key() -> Result<keys::PrivateKey> {
    let key_path = "host_key";

    if Path::new(key_path).exists() {
        println!("📝 Loading existing host key from {}", key_path);
        let key_data = fs::read_to_string(key_path).await?;
        let key = keys::decode_secret_key(&key_data, None)?;
        Ok(key)
    } else {
        println!("🔑 Generating new host key...");
        let key_pair = keys::PrivateKey::random(&mut rand::thread_rng(), keys::Algorithm::Ed25519)?;

        // Save the key
        let mut encoded = Vec::new();
        keys::encode_pkcs8_pem(&key_pair, &mut encoded)?;
        fs::write(key_path, &encoded).await?;
        println!("💾 Host key saved to {}", key_path);

        Ok(key_pair)
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    println!("🚀 Starting TALNET's SSH Blog server...");

    // Load blog posts from directory
    let posts = load_posts().await?;

    // Load or generate a persistent host key
    let key_pair = load_or_generate_host_key().await?;

    let config = server::Config {
        server_id: SshId::Standard("SSH-2.0-TALNET-BLOG".to_string()),
        keys: vec![key_pair],
        ..Default::default()
    };

    let config = Arc::new(config);
    let mut server = AppServer {
        posts: Arc::new(posts),
    };

    let addr = "0.0.0.0:2222";
    println!("✅ Server listening on {}", addr);
    println!("📝 Connect with: ssh -p 2222 yourname@localhost");
    println!("   (any username works, no password needed)\n");

    server.run_on_address(config, addr).await?;

    Ok(())
}
