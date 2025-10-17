# UTC_NOW

A simple Rust CLI tool that displays the current time in both UTC and local timezone in ISO-8601 format.

## Output Format

```
UTC: 2025-10-17T18:37:42.211Z
LOCAL: 2025-10-17T14:37:42.211-04:00
```

## Installation

### Option 1: Install to local bin

```bash
./install.sh
```

This will build the project and copy the binary to `~/.local/bin/UTC_NOW`. Make sure `~/.local/bin` is in your PATH.

### Option 2: Build and run directly

```bash
cargo build --release
./target/release/UTC_NOW
```

## Usage

Once installed, simply run:

```bash
UTC_NOW
```

## Dependencies

- `chrono` - For date and time handling with timezone support

## Features

- Displays current UTC time in ISO-8601 format with milliseconds
- Displays current local time in ISO-8601 format with timezone offset
- Fast execution and minimal dependencies
- Cross-platform support