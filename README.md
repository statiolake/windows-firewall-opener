# Windows Firewall Opener

Temporarily opens Windows firewall ports using Rust.

## Overview

A CLI tool that creates temporary inbound firewall rules and automatically removes them when the program is terminated (Ctrl+C).

## Prerequisites

- Windows OS
- [gsudo](https://github.com/gerardog/gsudo) installed and in PATH
- PowerShell
- Rust toolchain

## Usage

```bash
# Open TCP port 8080
cargo run -- -p 8080

# Open UDP port 3000 with custom name
cargo run -- -p 3000 -r UDP -n MyApp

# Build and run executable
cargo build --release
./target/release/windows-firewall-opener -p 8080
```

Press Ctrl+C to remove the firewall rule and exit.

## Options

- `-p, --port <PORT>`: Port number to open
- `-r, --protocol <PROTOCOL>`: Protocol (TCP/UDP, default: TCP)  
- `-n, --name <NAME>`: Display name for firewall rule (default: TempPort)