# TALNET's SSH Blog

An SSH-based blog server written in Rust. Instead of serving content through a web browser, users connect via SSH and navigate through blog posts using a terminal interface.

## Features

- 🔐 SSH-based Access (simply do ssh tinaunglin.net)
- 📚 Dynamic blog post loading from markdown files
- 🎨 Colorful terminal UI with ANSI escape codes
- 🔑 Persistent Ed25519 host key generation
- 🛡️ Username sanitization for security

## Prerequisites

- Rust 1.70 or higher
- Cargo

## Installation

```bash
# Clone the repository
git clone <your-repo-url>
cd sblog

# Build the project
cargo build --release
```

## Usage

### Running the Server

```bash
# Development mode
cargo run

# Production mode
cargo run --release
```

The server will start on `0.0.0.0:2222` by default.

### Connecting to the Blog

```bash
ssh -p 2222 yourname@localhost
```

Replace `localhost` with your server's IP address if connecting remotely. Any username works - no password required!

### Navigation

Once connected:
- Press `1-9` to read a blog post
- Press `b` or `h` to return to home
- Press `q` to quit

## Adding Blog Posts

Blog posts are stored in the `posts/` directory as markdown files with frontmatter:

```markdown
---
title: Your Post Title
date: 2025-10-08
---

Your post content goes here...
```

The filename should follow the format: `YYYY-MM-DD-slug.md`

Posts are automatically sorted by date (newest first) and loaded when the server starts.

## Architecture

- **AppServer**: SSH server implementation using the `russh` library
- **AppHandler**: Handles client sessions, authentication, and user input
- **BlogPost**: Parses markdown files with YAML frontmatter

## Security

- All authentication methods accept connections (this is a read-only blog)
- Usernames are sanitized to prevent injection attacks
- Host key is automatically generated and persisted in `host_key` file

## Configuration

- **Port**: Default is `2222` (configurable in `main.rs`)
- **Host Key**: Stored in `host_key` (auto-generated if missing)
- **Posts Directory**: `posts/` (created automatically if missing)

## Development

```bash
# Run in development mode with logs
cargo run

# Build for release
cargo build --release

# Run tests
cargo test
```

## License

MIT

## Author

TALNET ([@talnetd](https://twitter.com/talnetd))
- GitHub: [github.com/talnetd](https://github.com/talnetd)
- Email: tinaunglin@linux.com
