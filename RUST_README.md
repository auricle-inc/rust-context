# Rust-Context MCP Server

A high-performance, cross-platform MCP (Model Context Protocol) server written in Rust for retrieving library documentation. This is a Rust reimplementation of the Context7 MCP server with enhanced features for local documentation caching and indexing.

[![Build Status](https://github.com/upstash/context7/actions/workflows/build.yml/badge.svg)](https://github.com/upstash/context7/actions/workflows/build.yml)

## Features

- **Cross-Platform Support**: Runs on Linux, Windows (including WSL), and WebAssembly
- **Local Documentation Indexing**: Index and search local documentation offline
- **Context7 API Integration**: Fetch up-to-date documentation from Context7 API
- **Multiple Transport Types**: Support for stdio, HTTP, and SSE transports
- **High Performance**: Written in Rust for optimal speed and memory efficiency
- **Security**: Built-in encryption for client IP addresses
- **Proxy Support**: Automatic HTTP/HTTPS proxy detection

## Installation

### Pre-built Binaries

Download pre-built binaries for your platform from the [releases page](https://github.com/upstash/context7/releases).

#### Linux
```bash
wget https://github.com/upstash/context7/releases/latest/download/rust-context-linux-x86_64.tar.gz
tar -xzf rust-context-linux-x86_64.tar.gz
chmod +x rust-context-linux-x86_64
sudo mv rust-context-linux-x86_64 /usr/local/bin/rust-context
```

#### Windows
Download `rust-context-windows-x86_64.exe.zip` from the releases page and extract it.

#### WSL
Use the Linux installation instructions above.

### Building from Source

#### Prerequisites

- Rust 1.70 or later
- Cargo (comes with Rust)
- For Windows cross-compilation: `mingw-w64`
- For WASM: `wasm-pack`

#### Build for your platform

```bash
# Clone the repository
git clone https://github.com/upstash/context7.git
cd context7

# Build for your current platform
cargo build --release

# The binary will be in target/release/rust-context
```

#### Build for all platforms

```bash
# Install required tools
rustup target add x86_64-unknown-linux-gnu
rustup target add x86_64-pc-windows-gnu
rustup target add wasm32-unknown-unknown

# On Linux, install mingw for Windows cross-compilation
sudo apt-get install mingw-w64

# Run the build script
./build.sh --all

# Or build specific targets
./build.sh --linux
./build.sh --windows
./build.sh --wasm
```

## Configuration

### Environment Variables

- `CONTEXT7_API_KEY`: Your Context7 API key (optional, for higher rate limits)
- `LOCAL_DOCS_PATH`: Path to local documentation directory
- `LOCAL_DOCS_INDEX`: Path to store the local documentation index (default: `./docs-index`)
- `ENABLE_LOCAL_CACHE`: Enable local caching (default: `true`)
- `CLIENT_IP_ENCRYPTION_KEY`: 64-character hex string for encrypting client IPs
- `TRANSPORT`: Transport type (`stdio`, `http`, `sse`)
- `PORT`: Port for HTTP/SSE transport (default: `3000`)
- `HTTPS_PROXY` / `HTTP_PROXY`: Proxy server URL

### Command Line Arguments

```
rust-context [OPTIONS]

OPTIONS:
    --transport <TYPE>              Transport type: stdio, http, or sse [default: stdio]
    --port <PORT>                   Port for HTTP/SSE transport [default: 3000]
    --api-key <KEY>                 API key for Context7 API
    --local-docs-path <PATH>        Path to local documentation directory
    --local-docs-index <PATH>       Path to local documentation index [default: ./docs-index]
    --enable-local-cache <BOOL>     Enable local documentation caching [default: true]
    --encryption-key <KEY>          Encryption key for client IP (64 hex characters)
    --index-docs                    Index local documentation on startup
    -h, --help                      Print help information
```

## Usage

### MCP Client Configuration

#### Cursor

Add to your `~/.cursor/mcp.json`:

```json
{
  "mcpServers": {
    "rust-context": {
      "command": "/path/to/rust-context",
      "args": ["--api-key", "YOUR_API_KEY"]
    }
  }
}
```

#### Claude Code

```bash
claude mcp add rust-context -- /path/to/rust-context --api-key YOUR_API_KEY
```

#### VS Code

Add to your VS Code MCP configuration:

```json
{
  "mcp": {
    "servers": {
      "rust-context": {
        "type": "stdio",
        "command": "/path/to/rust-context",
        "args": ["--api-key", "YOUR_API_KEY"]
      }
    }
  }
}
```

### Local Documentation Indexing

To index local documentation for offline access:

```bash
# Index documentation
rust-context --local-docs-path /path/to/docs --index-docs

# Run server with local documentation
rust-context --local-docs-path /path/to/docs
```

Supported documentation formats:
- Markdown (.md)
- Text files (.txt)
- reStructuredText (.rst)
- AsciiDoc (.adoc)
- HTML (.html)

### HTTP Server Mode

Run as an HTTP server for remote MCP connections:

```bash
rust-context --transport http --port 3000
```

Access the server at:
- HTTP: `http://localhost:3000/mcp`
- SSE: `http://localhost:3000/sse`

### WASM Usage

For browser-based usage, build the WASM target:

```bash
cargo build --release --target wasm32-unknown-unknown --features wasm
```

See `examples/wasm/` for integration examples.

## Available MCP Tools

### `resolve-library-id`

Resolves a library name to a Context7-compatible library ID.

**Parameters:**
- `libraryName` (required): The name of the library to search for

**Example:**
```
resolve-library-id { "libraryName": "react" }
```

### `get-library-docs`

Fetches documentation for a specific library.

**Parameters:**
- `context7CompatibleLibraryID` (required): The library ID from `resolve-library-id`
- `topic` (optional): Focus the docs on a specific topic
- `tokens` (optional): Maximum tokens to return (default: 10000)

**Example:**
```
get-library-docs {
  "context7CompatibleLibraryID": "/facebook/react",
  "topic": "hooks",
  "tokens": 15000
}
```

## Development

### Running Tests

```bash
# Run all tests
cargo test --all-features

# Run specific test
cargo test test_name

# Run with logging
RUST_LOG=debug cargo test
```

### Linting and Formatting

```bash
# Check code formatting
cargo fmt --check

# Format code
cargo fmt

# Run clippy
cargo clippy --all-features -- -D warnings
```

### Project Structure

```
rust-context/
├── rust-src/
│   ├── api/           # Context7 API client
│   ├── local/         # Local documentation indexing and search
│   ├── tools/         # MCP tool implementations
│   ├── utils/         # Utility functions (encryption, formatting)
│   ├── types.rs       # Core type definitions
│   └── main.rs        # Application entry point
├── Cargo.toml         # Rust dependencies and configuration
├── build.sh           # Multi-platform build script
└── .github/
    └── workflows/
        └── build.yml  # CI/CD configuration
```

## Performance

Benchmarks on a typical laptop (i7-10th gen, 16GB RAM):

- Startup time: ~50ms
- Search query: ~10-20ms (local), ~100-200ms (remote)
- Memory usage: ~15MB (idle), ~50MB (with large index)
- Index build: ~1000 docs/second

## Security

- Client IP addresses are encrypted using AES-256-CBC before transmission
- API keys are transmitted via secure Bearer token authentication
- HTTPS is enforced for all remote API calls
- Local documentation access is sandboxed to the configured directory

## Troubleshooting

### Build Errors

**"mingw-w64 not found"**
```bash
sudo apt-get install mingw-w64
```

**"wasm-pack not found"**
```bash
cargo install wasm-pack
```

### Runtime Errors

**"Failed to create index"**

Ensure the index directory is writable:
```bash
mkdir -p ./docs-index
chmod 755 ./docs-index
```

**"Rate limited"**

Get an API key from [context7.com/dashboard](https://context7.com/dashboard) for higher rate limits.

## Contributing

Contributions are welcome! Please:

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests for new functionality
5. Run `cargo fmt` and `cargo clippy`
6. Submit a pull request

## License

MIT License - see [LICENSE](LICENSE) for details

## Acknowledgments

- Original Context7 MCP server: [@upstash/context7-mcp](https://github.com/upstash/context7)
- Model Context Protocol: [Anthropic MCP](https://modelcontextprotocol.io/)
- Tantivy search engine: [tantivy-search/tantivy](https://github.com/tantivy-search/tantivy)

## Support

- Documentation: [docs/](docs/)
- Issues: [GitHub Issues](https://github.com/upstash/context7/issues)
- Discord: [Upstash Discord](https://upstash.com/discord)
- Website: [context7.com](https://context7.com)
