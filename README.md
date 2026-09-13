# md-web-view

A Rust CLI tool that converts Markdown to styled HTML and opens it in your default browser.

❤️  ✨ Vibe Coded ✨ with love in Philadelphia 🔔

## Features

- **Multiple Input Methods**: Read markdown from a file path or stdin
- **Extended Markdown Support**: Tables, strikethrough, task lists, footnotes, and code blocks
- **Beautiful Styling**: Automatic styling with [Pico CSS](https://picocss.com/) v2
- **Syntax Highlighting**: Code blocks with [highlight.js](https://highlightjs.org/) (190+ languages)
- **Mermaid Diagrams**: ` ```mermaid ` code blocks render as diagrams via [Mermaid.js](https://mermaid.js.org/)
- **Flexible Output**: Save to file or use temporary preview
- **Scriptable**: `--no-open` flag for automation workflows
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

### Basic Usage

```bash
# Preview a markdown file
md-web-view README.md

# Read from stdin
echo "# Hello World" | md-web-view

# Pipe from another command
cat document.md | md-web-view
```

### Advanced Options

```bash
# Save to a specific file (instead of temp)
md-web-view README.md --output docs/index.html

# Generate HTML without opening browser (for scripts)
md-web-view doc.md --no-open

# Combine flags for batch processing
md-web-view tutorial.md -o output/tutorial.html --no-open

# Delete the temp preview as soon as the command exits
md-web-view doc.md --ephemeral
```

### Command-Line Options

- `--output, -o <PATH>` - Write HTML to a specific file instead of temp
- `--no-open` - Skip opening browser, just print file path
- `--ephemeral, -e` - Delete the temporary preview when the command exits (leaves nothing behind, but the browser's Back button will find the page gone)
- `--help` - Show help information
- `--version` - Show version information

## Supported Markdown Features

- **Headers**: `# H1` through `###### H6`
- **Bold**: `**bold**` or `__bold__`
- **Italic**: `*italic*` or `_italic_`
- **Strikethrough**: `~~strikethrough~~`
- **Links**: `[text](url)`
- **Images**: `![alt](url)`
- **Code Blocks**: ` ```language ... ``` `
- **Mermaid Diagrams**: ` ```mermaid ... ``` ` rendered as diagrams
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

### Code Block with Syntax Highlighting

```bash
md-web-view <<EOF
# Rust Example

\`\`\`rust
fn factorial(n: u64) -> u64 {
    match n {
        0 => 1,
        _ => n * factorial(n - 1),
    }
}
\`\`\`

Code blocks automatically get syntax highlighting!
EOF
```

### Batch Processing Multiple Files

```bash
# Convert all markdown files to HTML
for file in *.md; do
  md-web-view "$file" \
    --output "html/${file%.md}.html" \
    --no-open
done

echo "Generated HTML files in html/ directory"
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

## How It Works

1. Reads markdown content from file or stdin
2. Converts markdown to HTML using `pulldown-cmark` with extended syntax
3. Wraps HTML in a complete document with Pico CSS styling and highlight.js
4. Writes the HTML to a temporary file (or specified output file)
5. Opens the file in your default browser (unless `--no-open` is used)
6. Leaves the temporary file in place so the page stays loadable (e.g. after following a link and going back); the OS reclaims the system temp directory on its own schedule. With `--ephemeral`, the file is deleted as soon as the command exits (after a 3 second grace period for the browser to load it)

## Use Cases

- **Quick Previews**: View your markdown documents with beautiful styling
- **Documentation**: Generate styled HTML docs from markdown sources
- **Static Sites**: Convert markdown to deployable HTML files
- **CI/CD**: Generate documentation in automated pipelines
- **Batch Processing**: Convert multiple markdown files at once
- **Code Reviews**: Preview markdown with syntax-highlighted code examples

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
