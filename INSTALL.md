# Installation Guide

This guide covers installation of rust-context MCP server on Windows, Linux, WSL, and WASM targets.

## Table of Contents

- [Linux](#linux)
- [Windows](#windows)
- [WSL (Windows Subsystem for Linux)](#wsl)
- [WASM (WebAssembly)](#wasm)
- [Building from Source](#building-from-source)

## Linux

### Option 1: Pre-built Binary

1. Download the latest release:
```bash
wget https://github.com/upstash/context7/releases/latest/download/rust-context-linux-x86_64.tar.gz
```

2. Extract and install:
```bash
tar -xzf rust-context-linux-x86_64.tar.gz
chmod +x rust-context-linux-x86_64
sudo mv rust-context-linux-x86_64 /usr/local/bin/rust-context
```

3. Verify installation:
```bash
rust-context --help
```

### Option 2: Using Cargo

```bash
cargo install --git https://github.com/upstash/context7.git rust-context
```

### Configuration

Create a configuration file at `~/.config/rust-context/config.toml`:

```toml
[server]
api_key = "your-api-key-here"
enable_local_cache = true

[local]
docs_path = "/path/to/local/docs"
index_path = "~/.cache/rust-context/index"
```

### Setting up with MCP Clients

#### Cursor

Edit `~/.cursor/mcp.json`:
```json
{
  "mcpServers": {
    "rust-context": {
      "command": "/usr/local/bin/rust-context",
      "args": ["--api-key", "YOUR_API_KEY"]
    }
  }
}
```

#### Claude Code

```bash
claude mcp add rust-context -- /usr/local/bin/rust-context --api-key YOUR_API_KEY
```

## Windows

### Option 1: Pre-built Binary

1. Download `rust-context-windows-x86_64.exe.zip` from the [releases page](https://github.com/upstash/context7/releases)

2. Extract to a folder, e.g., `C:\Program Files\rust-context\`

3. Add to PATH:
   - Open System Properties → Environment Variables
   - Under System Variables, find `Path`
   - Click Edit → New
   - Add `C:\Program Files\rust-context`
   - Click OK

4. Verify installation (open new cmd/PowerShell):
```powershell
rust-context --help
```

### Option 2: Using Cargo

```powershell
cargo install --git https://github.com/upstash/context7.git rust-context
```

### Configuration

Create a configuration file at `%APPDATA%\rust-context\config.toml`:

```toml
[server]
api_key = "your-api-key-here"
enable_local_cache = true

[local]
docs_path = "C:\\Users\\YourName\\Documents\\docs"
index_path = "%LOCALAPPDATA%\\rust-context\\index"
```

### Setting up with MCP Clients

#### Cursor

Edit `%USERPROFILE%\.cursor\mcp.json`:
```json
{
  "mcpServers": {
    "rust-context": {
      "command": "C:\\Program Files\\rust-context\\rust-context-windows-x86_64.exe",
      "args": ["--api-key", "YOUR_API_KEY"]
    }
  }
}
```

#### VS Code

Edit your VS Code settings:
```json
{
  "mcp": {
    "servers": {
      "rust-context": {
        "type": "stdio",
        "command": "C:\\Program Files\\rust-context\\rust-context-windows-x86_64.exe",
        "args": ["--api-key", "YOUR_API_KEY"]
      }
    }
  }
}
```

## WSL

WSL users can follow the [Linux installation instructions](#linux) as WSL provides a full Linux environment.

### Additional WSL-specific Notes

1. Access Windows files from WSL:
```bash
# Windows C: drive is at /mnt/c
rust-context --local-docs-path /mnt/c/Users/YourName/Documents/docs
```

2. For better performance, keep documentation and index on the Linux filesystem:
```bash
rust-context --local-docs-path ~/docs --local-docs-index ~/.cache/rust-context/index
```

## WASM

### Browser Usage

1. Download the WASM binary:
```bash
wget https://github.com/upstash/context7/releases/latest/download/rust-context-wasm32.tar.gz
tar -xzf rust-context-wasm32.tar.gz
```

2. Include in your web application:

```html
<!DOCTYPE html>
<html>
<head>
    <title>Rust-Context WASM</title>
    <script type="module">
        import init, { search_libraries } from './rust-context-wasm32.js';

        async function run() {
            await init();
            const results = await search_libraries('react');
            console.log(results);
        }

        run();
    </script>
</head>
<body>
    <h1>Rust-Context WASM Example</h1>
    <div id="results"></div>
</body>
</html>
```

### Node.js WASM Usage

```javascript
const { search_libraries, get_library_docs } = require('./rust-context-wasm32');

async function main() {
    const results = await search_libraries('react');
    console.log(results);

    const docs = await get_library_docs('/facebook/react', { tokens: 10000 });
    console.log(docs);
}

main();
```

## Building from Source

### Prerequisites

- Rust 1.70 or later
- Git

### Clone and Build

```bash
# Clone the repository
git clone https://github.com/upstash/context7.git
cd context7

# Build for your current platform
cargo build --release

# Binary will be at target/release/rust-context (or .exe on Windows)
```

### Cross-compilation

#### Linux → Windows

```bash
# Install Windows target
rustup target add x86_64-pc-windows-gnu

# Install mingw-w64
sudo apt-get install mingw-w64  # Debian/Ubuntu
# or
sudo dnf install mingw64-gcc    # Fedora

# Build
cargo build --release --target x86_64-pc-windows-gnu
```

#### Build WASM

```bash
# Install WASM target
rustup target add wasm32-unknown-unknown

# Install wasm-pack
cargo install wasm-pack

# Build
cargo build --release --target wasm32-unknown-unknown --features wasm
# or use wasm-pack
wasm-pack build --target web
```

#### Build All Targets

Use the provided build script:

```bash
./build.sh --all
```

Build artifacts will be in the `dist/` directory.

## Troubleshooting

### Linux

**"Permission denied"**
```bash
chmod +x /usr/local/bin/rust-context
```

**"Library not found"**

Install required dependencies:
```bash
# Debian/Ubuntu
sudo apt-get install libssl-dev pkg-config

# Fedora
sudo dnf install openssl-devel
```

### Windows

**"VCRUNTIME140.dll not found"**

Install [Microsoft Visual C++ Redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe)

**"rust-context is not recognized"**

Ensure the installation directory is in your PATH and restart your terminal.

### WASM

**"WebAssembly module failed to compile"**

Ensure you're using a modern browser that supports WebAssembly:
- Chrome 57+
- Firefox 52+
- Safari 11+
- Edge 79+

## Uninstallation

### Linux
```bash
sudo rm /usr/local/bin/rust-context
rm -rf ~/.config/rust-context
rm -rf ~/.cache/rust-context
```

### Windows
```powershell
Remove-Item "C:\Program Files\rust-context" -Recurse
Remove-Item "$env:APPDATA\rust-context" -Recurse
Remove-Item "$env:LOCALAPPDATA\rust-context" -Recurse
```

Remove from PATH through System Properties → Environment Variables.

### Cargo Installation
```bash
cargo uninstall rust-context
```

## Getting Help

- Documentation: [RUST_README.md](RUST_README.md)
- Issues: [GitHub Issues](https://github.com/upstash/context7/issues)
- Discord: [Upstash Discord](https://upstash.com/discord)
