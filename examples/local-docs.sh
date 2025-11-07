#!/bin/bash

# Example: Index and search local documentation

set -e

# Create example documentation
mkdir -p example-docs

cat > example-docs/getting-started.md << 'EOF'
# Getting Started

Welcome to the example documentation!

## Installation

To install, run:
```
cargo install rust-context
```

## Usage

Basic usage:
```
rust-context --help
```
EOF

cat > example-docs/api-reference.md << 'EOF'
# API Reference

## Functions

### search(query: String)

Searches the documentation for the given query.

**Parameters:**
- `query`: The search term

**Returns:**
- Array of search results
EOF

# Index the documentation
echo "Indexing documentation..."
cargo run --features local-docs -- \
    --local-docs-path ./example-docs \
    --local-docs-index ./example-index \
    --index-docs

echo "Documentation indexed successfully!"
echo ""
echo "To use the indexed documentation, run:"
echo "cargo run --features local-docs -- --local-docs-path ./example-docs --local-docs-index ./example-index"
