# md-web-view

A Rust CLI tool that converts Markdown to styled HTML and opens it in your default browser.

❤️  ✨ Vibe Coded ✨ with love in Philadelphia 🔔

## Features

- **Multiple Input Methods**: Read markdown from a file path or stdin
- **Extended Markdown Support**: Tables, strikethrough, task lists, footnotes, and code blocks
- **Beautiful Styling**: Automatic styling with [Pico CSS](https://picocss.com/) v2
- **Cross-Platform**: Works on macOS, Linux, and Windows
- **Zero Configuration**: No setup required, just run and view

## Installation

### From Source

```bash
cargo install --path .
```

Or clone and build:

```bash
git clone <repository-url>
cd md-web-view
cargo build --release
```

The binary will be available at `target/release/md-web-view`.

## Usage

### From a File

```bash
md-web-view README.md
```

### From stdin

```bash
echo "# Hello World" | md-web-view
```

```bash
cat document.md | md-web-view
```

### Using Process Substitution

```bash
md-web-view <(echo "# My Document\n\nContent here")
```

## Supported Markdown Features

- **Headers**: `# H1` through `###### H6`
- **Bold**: `**bold**` or `__bold__`
- **Italic**: `*italic*` or `_italic_`
- **Strikethrough**: `~~strikethrough~~`
- **Links**: `[text](url)`
- **Images**: `![alt](url)`
- **Code Blocks**: ` ```language ... ``` `
- **Inline Code**: `` `code` ``
- **Lists**: Ordered and unordered
- **Task Lists**: `- [ ]` and `- [x]`
- **Tables**: GitHub-style tables
- **Footnotes**: `[^1]` with definitions
- **Blockquotes**: `> quote`
- **Horizontal Rules**: `---` or `***`

## Examples

### Basic Document

```bash
md-web-view <<EOF
# My Title

This is a **bold** statement with *italic* emphasis.

## Features

- Item 1
- Item 2
- Item 3
EOF
```

### Table Example

```bash
md-web-view <<EOF
# Data Table

| Name    | Age | City          |
|---------|-----|---------------|
| Alice   | 30  | San Francisco |
| Bob     | 25  | New York      |
| Charlie | 35  | Seattle       |
EOF
```

### Code Block Example

```bash
md-web-view <<EOF
# Code Example

\`\`\`rust
fn main() {
    println!("Hello, world!");
}
\`\`\`
EOF
```

## How It Works

1. Reads markdown content from file or stdin
2. Converts markdown to HTML using `pulldown-cmark` with extended syntax
3. Wraps HTML in a complete document with Pico CSS styling
4. Writes the HTML to a temporary file
5. Opens the file in your default browser
6. Cleans up the temporary file after 3 seconds

## Development

### Running Tests

```bash
cargo test
```

### Linting

```bash
cargo clippy -- -D warnings
```

### Formatting

```bash
cargo fmt
```

### Pre-Commit Checks

Before committing, always run:

```bash
cargo test && cargo clippy -- -D warnings && cargo fmt
```

## Dependencies

- [clap](https://github.com/clap-rs/clap) - CLI argument parsing
- [pulldown-cmark](https://github.com/raphlinus/pulldown-cmark) - Markdown parsing and HTML conversion
- [tempfile](https://github.com/Stebalien/tempfile) - Cross-platform temporary file handling
- [anyhow](https://github.com/dtolnay/anyhow) - Error handling

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

The MIT License is a permissive license that allows commercial use, modification, distribution, and private use with minimal restrictions.

## Contributing

Contributions are welcome! Please ensure:

1. All tests pass (`cargo test`)
2. Code passes clippy checks (`cargo clippy -- -D warnings`)
3. Code is formatted (`cargo fmt`)
4. Commit messages explain *why* changes were made, not just what
