# unminijs

A fast JavaScript unminifier/beautifier CLI tool written in Rust using SWC parser.

## caution
this is ai generated code, using copilot cli. 

## Features

- Fetch and unminify JavaScript from URLs
- Unminify JavaScript files
- Unminify JavaScript code directly from command line
- Fast parsing and formatting using SWC
- Supports modern JavaScript and TypeScript syntax

## Installation

```bash
cargo build --release
```

The binary will be available at `target/release/unminijs`

## Usage

### Unminify from URL

```bash
unminijs --url https://example.com/minified.js
```

### Unminify from file

```bash
unminijs --file minified.js
```

### Unminify with output file

```bash
unminijs --url https://example.com/minified.js --output unminified.js
```

### Unminify code directly

```bash
unminijs --code "const x=1;function test(){return x;}"
```

## Options

- `-u, --url <URL>` - Fetch JavaScript from a URL
- `-f, --file <FILE>` - Read JavaScript from a file
- `-c, --code <CODE>` - JavaScript code to unminify
- `-o, --output <OUTPUT>` - Output file path (prints to stdout if not provided)
- `-h, --help` - Print help information
- `-V, --version` - Print version information

## Examples

```bash
# Fetch and unminify from URL, save to file
unminijs --url https://cdnjs.cloudflare.com/ajax/libs/react/18.2.0/umd/react.production.min.js --output react.js

# Unminify local file
unminijs --file ./dist/bundle.min.js --output ./dist/bundle.js

# Quick unminify without saving
unminijs --code "const a=(x)=>x*2;console.log(a(5));"
```

owned by [nk4dev](https://nk4dev.github.io/g)