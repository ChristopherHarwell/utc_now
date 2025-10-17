#!/bin/bash

# Build the project
cargo build --release

# Create a local bin directory if it doesn't exist
mkdir -p ~/.local/bin

# Copy the binary to the local bin directory
cp target/release/UTC_NOW ~/.local/bin/

echo "UTC_NOW has been installed to ~/.local/bin/UTC_NOW"
echo ""
echo "Make sure ~/.local/bin is in your PATH by adding this to your shell profile:"
echo 'export PATH="$HOME/.local/bin:$PATH"'
echo ""
echo "Then you can run: UTC_NOW"