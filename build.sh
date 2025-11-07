#!/bin/bash

# Build script for rust-context MCP server
# Supports multiple platforms: Linux, Windows, and WASM

set -e

# Colors for output
GREEN='\033[0;32m'
BLUE='\033[0;34m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# Configuration
CARGO_FLAGS="--release"
BIN_NAME="rust-context"
DIST_DIR="dist"

echo -e "${BLUE}Building rust-context MCP server...${NC}"

# Clean previous builds
echo -e "${GREEN}Cleaning previous builds...${NC}"
cargo clean
rm -rf "${DIST_DIR}"
mkdir -p "${DIST_DIR}"

# Function to build for a specific target
build_target() {
    local target=$1
    local platform_name=$2
    local features=$3

    echo -e "${GREEN}Building for ${platform_name} (${target})...${NC}"

    if [ -n "$features" ]; then
        cargo build ${CARGO_FLAGS} --target "${target}" --features "${features}"
    else
        cargo build ${CARGO_FLAGS} --target "${target}"
    fi

    # Copy binary to dist directory
    local binary_name="${BIN_NAME}"
    local binary_path="target/${target}/release/${binary_name}"

    if [ "$target" = "x86_64-pc-windows-gnu" ]; then
        binary_path="${binary_path}.exe"
        binary_name="${binary_name}.exe"
    fi

    if [ -f "$binary_path" ]; then
        local dist_name="${BIN_NAME}-${platform_name}"
        if [ "$target" = "x86_64-pc-windows-gnu" ]; then
            dist_name="${dist_name}.exe"
        fi

        cp "$binary_path" "${DIST_DIR}/${dist_name}"
        echo -e "${GREEN}✓ Built: ${DIST_DIR}/${dist_name}${NC}"

        # Create archive
        pushd "${DIST_DIR}" > /dev/null
        if [ "$target" = "x86_64-pc-windows-gnu" ]; then
            zip "${BIN_NAME}-${platform_name}.zip" "${dist_name}"
        else
            tar -czf "${BIN_NAME}-${platform_name}.tar.gz" "${dist_name}"
        fi
        popd > /dev/null

        echo -e "${GREEN}✓ Archived: ${DIST_DIR}/${BIN_NAME}-${platform_name}${NC}"
    else
        echo -e "${RED}✗ Binary not found: ${binary_path}${NC}"
        return 1
    fi
}

# Parse command line arguments
TARGETS=()
BUILD_ALL=false

if [ $# -eq 0 ]; then
    BUILD_ALL=true
else
    while [ $# -gt 0 ]; do
        case "$1" in
            --all)
                BUILD_ALL=true
                ;;
            --linux)
                TARGETS+=("linux")
                ;;
            --windows)
                TARGETS+=("windows")
                ;;
            --wasm)
                TARGETS+=("wasm")
                ;;
            *)
                echo "Unknown option: $1"
                echo "Usage: $0 [--all | --linux --windows --wasm]"
                exit 1
                ;;
        esac
        shift
    done
fi

# Build targets
if [ "$BUILD_ALL" = true ]; then
    TARGETS=("linux" "windows" "wasm")
fi

for target in "${TARGETS[@]}"; do
    case "$target" in
        linux)
            # Install target if not present
            rustup target add x86_64-unknown-linux-gnu 2>/dev/null || true
            build_target "x86_64-unknown-linux-gnu" "linux-x86_64" ""
            ;;
        windows)
            # Install target if not present
            rustup target add x86_64-pc-windows-gnu 2>/dev/null || true

            # Check if mingw-w64 is available
            if ! command -v x86_64-w64-mingw32-gcc &> /dev/null; then
                echo -e "${RED}Warning: mingw-w64 not found. Windows cross-compilation may fail.${NC}"
                echo -e "${BLUE}Install with: sudo apt-get install mingw-w64${NC}"
            fi

            build_target "x86_64-pc-windows-gnu" "windows-x86_64" ""
            ;;
        wasm)
            # Install target if not present
            rustup target add wasm32-unknown-unknown 2>/dev/null || true

            # Check if wasm-pack is available
            if ! command -v wasm-pack &> /dev/null; then
                echo -e "${BLUE}Installing wasm-pack...${NC}"
                cargo install wasm-pack 2>/dev/null || true
            fi

            build_target "wasm32-unknown-unknown" "wasm32" "wasm"
            ;;
    esac
done

echo -e "${GREEN}✓ All builds completed successfully!${NC}"
echo -e "${BLUE}Build artifacts are in: ${DIST_DIR}/${NC}"
ls -lh "${DIST_DIR}"
