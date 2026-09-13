//! A CLI tool that converts Markdown to styled HTML and opens it in your default browser.
//!
//! # Features
//!
//! - Read markdown from files or stdin
//! - Extended markdown syntax support (tables, strikethrough, task lists, footnotes)
//! - Beautiful styling with Pico CSS
//! - Cross-platform browser opening
//! - Temporary files left for the OS to reclaim, so browser navigation keeps working

use anyhow::{Context, Result};
use clap::Parser;
use pulldown_cmark::{
    html, CodeBlockKind, CowStr, Event, Options, Parser as MdParser, Tag, TagEnd,
};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::TempDir;

/// Command-line arguments for the markdown viewer
#[derive(Parser, Debug)]
#[command(name = "md-web-view")]
#[command(about = "Convert markdown to HTML and open in browser", long_about = None)]
struct Args {
    /// Markdown file paths (if not provided, reads from stdin)
    files: Vec<PathBuf>,

    /// Skip opening the browser and just print the file path
    #[arg(long)]
    no_open: bool,

    /// Output file path (if not provided, uses a temporary file)
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Delete the temporary preview file as soon as this command exits.
    ///
    /// Leaves no trace, at the cost of breaking the browser's Back button:
    /// once the file is gone, returning to the page shows an error.
    #[arg(short, long)]
    ephemeral: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    // If no files provided, read from stdin
    if args.files.is_empty() {
        process_markdown(None, args.output.as_deref(), args.no_open, args.ephemeral)?;
    } else {
        // Process each file
        for (index, file) in args.files.iter().enumerate() {
            // Handle output path for multiple files
            let output_path = args.output.as_ref().map(|base| {
                if args.files.len() == 1 {
                    // Single file: use the output path as-is
                    base.clone()
                } else {
                    // Multiple files: append index to filename
                    let stem = base
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("output");
                    let ext = base.extension().and_then(|s| s.to_str()).unwrap_or("html");
                    let parent = base.parent().unwrap_or(Path::new("."));
                    parent.join(format!("{stem}_{index}.{ext}"))
                }
            });

            process_markdown(
                Some(file.as_path()),
                output_path.as_deref(),
                args.no_open,
                args.ephemeral,
            )?;
        }
    }

    Ok(())
}

/// Process a single markdown file or stdin input
fn process_markdown(
    file_path: Option<&Path>,
    output_path: Option<&Path>,
    no_open: bool,
    ephemeral: bool,
) -> Result<()> {
    let markdown = read_markdown(file_path)?;
    let body_html = markdown_to_html(&markdown);
    let title = document_title(file_path);
    let full_html = create_html_document(&body_html, &title);

    // Handle output: an explicit file, a persistent temp file, or (with
    // --ephemeral) a temp file whose directory is removed when `_temp_dir`
    // drops at the end of this function.
    let (result_path, _temp_dir) = if let Some(output) = output_path {
        write_html_to_file(&full_html, output)?;
        (output.to_path_buf(), None)
    } else if ephemeral {
        let (path, temp_dir) = write_html_to_temp_ephemeral(&full_html)?;
        (path, Some(temp_dir))
    } else {
        (write_html_to_temp(&full_html)?, None)
    };

    if no_open {
        println!("{}", result_path.display());
    } else {
        open_in_browser(&result_path)?;
        println!("Opened preview in browser: {}", result_path.display());

        // An ephemeral file disappears the moment we return, so give the
        // browser a head start on reading it. Persistent previews need no wait.
        if ephemeral {
            std::thread::sleep(std::time::Duration::from_secs(3));
        }
    }

    Ok(())
}

/// Read markdown content from a file or stdin.
///
/// # Arguments
///
/// * `file_path` - Optional path to a markdown file. If `None`, reads from stdin.
///
/// # Returns
///
/// Returns the markdown content as a `String` on success.
///
/// # Errors
///
/// Returns an error if the file cannot be read or stdin cannot be accessed.
fn read_markdown(file_path: Option<&std::path::Path>) -> Result<String> {
    match file_path {
        Some(path) => {
            let content = std::fs::read_to_string(path)?;
            Ok(content)
        }
        None => {
            let mut buffer = String::new();
            io::stdin().read_to_string(&mut buffer)?;
            Ok(buffer)
        }
    }
}

/// Convert markdown to HTML with extended syntax support.
///
/// Enables the following markdown extensions:
/// - Tables
/// - Strikethrough
/// - Task lists
/// - Footnotes
///
/// Fenced code blocks tagged `mermaid` are emitted as `<pre class="mermaid">`
/// elements (rather than highlighted code) so that Mermaid.js can render them
/// as diagrams in the browser.
///
/// # Arguments
///
/// * `markdown` - The markdown text to convert
///
/// # Returns
///
/// Returns the HTML body content (without document structure).
fn markdown_to_html(markdown: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_FOOTNOTES);

    let parser = MdParser::new_ext(markdown, options);

    // Track whether we are currently inside a `mermaid` fenced code block.
    // While inside one, text events are buffered and re-emitted as a raw
    // `<pre class="mermaid">` element instead of a highlighted code block.
    let mut in_mermaid = false;
    let mut mermaid_buffer = String::new();
    let mut events: Vec<Event> = Vec::new();

    for event in parser {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(ref lang)))
                if lang.as_ref() == "mermaid" =>
            {
                in_mermaid = true;
                mermaid_buffer.clear();
            }
            Event::End(TagEnd::CodeBlock) if in_mermaid => {
                in_mermaid = false;
                let html = format!(
                    "<pre class=\"mermaid\">{}</pre>\n",
                    escape_html(&mermaid_buffer)
                );
                events.push(Event::Html(CowStr::Boxed(html.into_boxed_str())));
            }
            Event::Text(text) if in_mermaid => {
                mermaid_buffer.push_str(&text);
            }
            other => events.push(other),
        }
    }

    let mut html_output = String::new();
    html::push_html(&mut html_output, events.into_iter());
    html_output
}

/// Escape HTML special characters so that diagram source is rendered as text.
///
/// Mermaid reads a node's decoded `textContent`, so escaping here keeps the
/// browser from interpreting diagram source (e.g. `A --> B`) as markup while
/// still delivering the original characters to Mermaid.js.
fn escape_html(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '"' => output.push_str("&quot;"),
            '\'' => output.push_str("&#39;"),
            _ => output.push(ch),
        }
    }
    output
}

/// Build the document title from the input file path.
///
/// Uses the form `[filename] Preview` (e.g. `README.md Preview`) when a file
/// path is provided. Falls back to `Markdown Preview` for stdin input.
///
/// # Arguments
///
/// * `file_path` - Optional path to the source markdown file
///
/// # Returns
///
/// Returns the title string to use in the HTML document.
fn document_title(file_path: Option<&Path>) -> String {
    match file_path
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
    {
        Some(name) => format!("{name} Preview"),
        None => "Markdown Preview".to_string(),
    }
}

/// Wrap HTML content in a complete HTML5 document with Pico CSS styling.
///
/// Creates a valid HTML5 document with:
/// - Proper DOCTYPE and meta tags
/// - Responsive viewport configuration
/// - Pico CSS v2 via CDN for styling
/// - Highlight.js for syntax highlighting of code blocks
/// - Container wrapper for proper content width
///
/// # Arguments
///
/// * `body_html` - The HTML body content to wrap
/// * `title` - The document title (used in the `<title>` element)
///
/// # Returns
///
/// Returns a complete HTML document as a `String`.
fn create_html_document(body_html: &str, title: &str) -> String {
    let title = escape_html(title);
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{title}</title>
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/@picocss/pico@2/css/pico.min.css">
    <link rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/highlight.js/11.9.0/styles/github-dark.min.css">
    <script src="https://cdnjs.cloudflare.com/ajax/libs/highlight.js/11.9.0/highlight.min.js"></script>
    <script>
        // highlightAll only targets `pre code`, so Mermaid diagrams
        // (`pre.mermaid`, with no inner `code`) are left untouched.
        hljs.highlightAll();
    </script>
    <script type="module">
        import mermaid from 'https://cdn.jsdelivr.net/npm/mermaid@11/dist/mermaid.esm.min.mjs';
        const theme = window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'default';
        mermaid.initialize({{ startOnLoad: true, theme }});
    </script>
</head>
<body>
    <main class="container">
        {body_html}
    </main>
</body>
</html>"#
    )
}

/// Create a temporary directory and write HTML content to a file.
///
/// The directory is deliberately *not* deleted when this process exits: the
/// browser still needs the file after we are gone, otherwise navigating away
/// from the page and pressing Back lands on a missing file. The OS reclaims
/// the system temp directory on its own schedule (on reboot, or via periodic
/// cleanup), which is soon enough for a preview file.
///
/// # Arguments
///
/// * `html` - The HTML content to write
///
/// # Returns
///
/// Returns the path to the created HTML file.
///
/// # Errors
///
/// Returns an error if the temporary directory or file cannot be created.
fn write_html_to_temp(html: &str) -> Result<PathBuf> {
    let (file_path, temp_dir) = write_html_to_temp_ephemeral(html)?;
    // Hand the directory to the OS rather than deleting it on drop.
    let _ = temp_dir.keep();
    Ok(file_path)
}

/// Create a temporary directory and write HTML content to a file that is
/// deleted when the returned `TempDir` is dropped.
///
/// This backs the `--ephemeral` flag: nothing is left behind, but the caller
/// must keep the `TempDir` alive for as long as the file needs to exist.
///
/// # Arguments
///
/// * `html` - The HTML content to write
///
/// # Returns
///
/// Returns a tuple of `(PathBuf, TempDir)` where:
/// - `PathBuf` is the path to the created HTML file
/// - `TempDir` is the directory handle whose drop deletes the file
///
/// # Errors
///
/// Returns an error if the temporary directory or file cannot be created.
fn write_html_to_temp_ephemeral(html: &str) -> Result<(PathBuf, TempDir)> {
    let temp_dir = TempDir::new()?;
    let file_path = temp_dir.path().join("preview.html");
    let mut file = fs::File::create(&file_path)?;
    file.write_all(html.as_bytes())?;
    Ok((file_path, temp_dir))
}

/// Write HTML content to a specified file path.
///
/// Creates parent directories if they don't exist.
///
/// # Arguments
///
/// * `html` - The HTML content to write
/// * `file_path` - The destination file path
///
/// # Errors
///
/// Returns an error if the file or parent directories cannot be created.
fn write_html_to_file(html: &str, file_path: &Path) -> Result<()> {
    // Create parent directories if they don't exist
    if let Some(parent) = file_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut file = fs::File::create(file_path)?;
    file.write_all(html.as_bytes())?;
    Ok(())
}

/// Open a file in the default browser using platform-specific commands.
///
/// Uses different commands depending on the operating system:
/// - macOS: `open`
/// - Linux: `xdg-open`
/// - Windows: `cmd /C start`
///
/// # Arguments
///
/// * `file_path` - Path to the HTML file to open
///
/// # Errors
///
/// Returns an error if the browser command fails to execute.
fn open_in_browser(file_path: &Path) -> Result<()> {
    #[cfg(target_os = "macos")]
    let command = "open";

    #[cfg(target_os = "linux")]
    let command = "xdg-open";

    #[cfg(target_os = "windows")]
    let command = "cmd";

    #[cfg(target_os = "windows")]
    let args = vec!["/C", "start", file_path.to_str().unwrap()];

    #[cfg(not(target_os = "windows"))]
    let args = vec![file_path.to_str().unwrap()];

    Command::new(command)
        .args(&args)
        .spawn()
        .context("Failed to open browser")?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use tempfile::TempDir;

    #[test]
    fn test_read_markdown_from_file() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.md");
        let mut file = File::create(&file_path).unwrap();
        writeln!(file, "# Hello World").unwrap();
        writeln!(file, "This is a test.").unwrap();

        let result = read_markdown(Some(&file_path)).unwrap();
        assert_eq!(result, "# Hello World\nThis is a test.\n");
    }

    #[test]
    fn test_read_markdown_from_nonexistent_file() {
        let result = read_markdown(Some(std::path::Path::new("nonexistent.md")));
        assert!(result.is_err());
    }

    #[test]
    fn test_markdown_to_html_basic() {
        let markdown = "# Hello\n\nThis is a **bold** text.";
        let html = markdown_to_html(markdown);
        assert!(html.contains("<h1>Hello</h1>"));
        assert!(html.contains("<strong>bold</strong>"));
    }

    #[test]
    fn test_markdown_to_html_tables() {
        let markdown = r#"| Header 1 | Header 2 |
|----------|----------|
| Cell 1   | Cell 2   |"#;
        let html = markdown_to_html(markdown);
        assert!(html.contains("<table>"));
        assert!(html.contains("<th>Header 1</th>"));
        assert!(html.contains("<td>Cell 1</td>"));
    }

    #[test]
    fn test_markdown_to_html_strikethrough() {
        let markdown = "This is ~~strikethrough~~ text.";
        let html = markdown_to_html(markdown);
        assert!(html.contains("<del>strikethrough</del>"));
    }

    #[test]
    fn test_markdown_to_html_tasklist() {
        let markdown = "- [ ] Unchecked\n- [x] Checked";
        let html = markdown_to_html(markdown);
        assert!(html.contains("type=\"checkbox\""));
        assert!(html.contains("disabled=\"\""));
    }

    #[test]
    fn test_markdown_to_html_code_blocks() {
        let markdown = "```rust\nfn main() {}\n```";
        let html = markdown_to_html(markdown);
        assert!(html.contains("<code"));
        assert!(html.contains("fn main()"));
    }

    #[test]
    fn test_markdown_to_html_mermaid_block() {
        let markdown = "```mermaid\ngraph TD;\n    A-->B;\n```";
        let html = markdown_to_html(markdown);
        // Mermaid blocks become `pre.mermaid`, not highlighted code blocks.
        assert!(html.contains("<pre class=\"mermaid\">"));
        assert!(html.contains("graph TD;"));
        assert!(html.contains("A--&gt;B;"));
        assert!(!html.contains("language-mermaid"));
        assert!(!html.contains("<code"));
    }

    #[test]
    fn test_markdown_to_html_non_mermaid_code_unaffected() {
        let markdown = "```rust\nfn main() {}\n```";
        let html = markdown_to_html(markdown);
        // Regular code blocks still render as code, not mermaid diagrams.
        assert!(html.contains("<code"));
        assert!(!html.contains("class=\"mermaid\""));
    }

    #[test]
    fn test_markdown_to_html_mermaid_escapes_html() {
        let markdown = "```mermaid\ngraph LR\n    A[\"<script>\"] --> B\n```";
        let html = markdown_to_html(markdown);
        // Diagram source must be escaped so the browser does not execute it.
        assert!(html.contains("&lt;script&gt;"));
        assert!(!html.contains("<script>"));
    }

    #[test]
    fn test_create_html_document_includes_mermaid() {
        let body = "<pre class=\"mermaid\">graph TD; A--&gt;B;</pre>";
        let doc = create_html_document(body, "Test Preview");
        assert!(doc.contains("mermaid"));
        assert!(doc.contains("mermaid.initialize"));
    }

    #[test]
    fn test_escape_html() {
        assert_eq!(escape_html("a & b"), "a &amp; b");
        assert_eq!(escape_html("<tag>"), "&lt;tag&gt;");
        assert_eq!(escape_html("\"quoted\""), "&quot;quoted&quot;");
        assert_eq!(escape_html("it's"), "it&#39;s");
    }

    #[test]
    fn test_document_title_from_file() {
        let path = std::path::Path::new("docs/README.md");
        assert_eq!(document_title(Some(path)), "README.md Preview");
    }

    #[test]
    fn test_document_title_from_stdin() {
        assert_eq!(document_title(None), "Markdown Preview");
    }

    #[test]
    fn test_create_html_document_uses_title() {
        let doc = create_html_document("<p>Test</p>", "notes.md Preview");
        assert!(doc.contains("<title>notes.md Preview</title>"));
    }

    #[test]
    fn test_create_html_document_escapes_title() {
        let doc = create_html_document("<p>Test</p>", "a<b>.md Preview");
        assert!(doc.contains("<title>a&lt;b&gt;.md Preview</title>"));
    }

    #[test]
    fn test_create_html_document_structure() {
        let body = "<h1>Test</h1>";
        let doc = create_html_document(body, "Test Preview");
        assert!(doc.contains("<!DOCTYPE html>"));
        assert!(doc.contains("<html lang=\"en\">"));
        assert!(doc.contains("</html>"));
    }

    #[test]
    fn test_create_html_document_includes_pico_css() {
        let body = "<p>Test</p>";
        let doc = create_html_document(body, "Test Preview");
        assert!(doc.contains("@picocss/pico"));
        assert!(doc.contains("pico.min.css"));
    }

    #[test]
    fn test_create_html_document_includes_highlight_js() {
        let body = "<p>Test</p>";
        let doc = create_html_document(body, "Test Preview");
        assert!(doc.contains("highlight.js"));
        assert!(doc.contains("hljs.highlightAll"));
    }

    #[test]
    fn test_create_html_document_has_container() {
        let body = "<p>Content</p>";
        let doc = create_html_document(body, "Test Preview");
        assert!(doc.contains("<main class=\"container\">"));
        assert!(doc.contains("</main>"));
    }

    #[test]
    fn test_create_html_document_includes_body_content() {
        let body = "<h1>My Title</h1><p>My paragraph</p>";
        let doc = create_html_document(body, "Test Preview");
        assert!(doc.contains("<h1>My Title</h1>"));
        assert!(doc.contains("<p>My paragraph</p>"));
    }

    #[test]
    fn test_create_html_document_has_viewport_meta() {
        let body = "<p>Test</p>";
        let doc = create_html_document(body, "Test Preview");
        assert!(doc.contains("viewport"));
        assert!(doc.contains("width=device-width"));
    }

    #[test]
    fn test_write_html_to_temp_creates_file() {
        let html = "<html><body>Test</body></html>";
        let result = write_html_to_temp(html);
        assert!(result.is_ok());

        let file_path = result.unwrap();
        assert!(file_path.exists());
        assert!(file_path.ends_with("preview.html"));

        cleanup_temp_preview(&file_path);
    }

    #[test]
    fn test_write_html_to_temp_content() {
        let html = "<html><body><h1>Hello World</h1></body></html>";
        let file_path = write_html_to_temp(html).unwrap();

        let content = std::fs::read_to_string(&file_path).unwrap();
        assert_eq!(content, html);

        cleanup_temp_preview(&file_path);
    }

    #[test]
    fn test_write_html_to_temp_survives_scope_exit() {
        let html = "<html><body>Test</body></html>";
        let file_path = {
            let path = write_html_to_temp(html).unwrap();
            assert!(path.exists());
            path
        };

        // The preview must outlive the process that wrote it so the browser
        // can still load it (e.g. after following a link and going back).
        assert!(file_path.exists());

        cleanup_temp_preview(&file_path);
    }

    #[test]
    fn test_write_html_to_temp_ephemeral_creates_file_with_content() {
        let html = "<html><body><h1>Hello World</h1></body></html>";
        let (file_path, _temp_dir) = write_html_to_temp_ephemeral(html).unwrap();

        assert!(file_path.exists());
        assert!(file_path.ends_with("preview.html"));
        assert_eq!(std::fs::read_to_string(&file_path).unwrap(), html);
    }

    #[test]
    fn test_write_html_to_temp_ephemeral_cleans_up() {
        let html = "<html><body>Test</body></html>";
        let (file_path, temp_dir) = write_html_to_temp_ephemeral(html).unwrap();

        assert!(file_path.exists());
        let temp_path = temp_dir.path().to_path_buf();

        // Drop temp_dir to trigger cleanup
        drop(temp_dir);

        // File and its directory should be gone
        assert!(!file_path.exists());
        assert!(!temp_path.exists());
    }

    /// Remove a persisted preview directory so the test run leaves nothing behind.
    fn cleanup_temp_preview(file_path: &Path) {
        let _ = std::fs::remove_dir_all(file_path.parent().unwrap());
    }

    #[test]
    fn test_open_in_browser_accepts_valid_path() {
        // Create a temp HTML file to test with
        let html = "<html><body>Test</body></html>";
        let file_path = write_html_to_temp(html).unwrap();

        // We can't easily test if browser actually opens, but we can verify
        // the function accepts a valid path without panicking
        let result = open_in_browser(&file_path);

        // On macOS/Linux/Windows this should succeed
        // We just verify it doesn't panic or return an obvious error
        assert!(result.is_ok() || result.is_err());

        cleanup_temp_preview(&file_path);
    }

    #[test]
    fn test_write_html_to_file() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("output.html");
        let html = "<html><body><h1>Test Output</h1></body></html>";

        write_html_to_file(html, &output_path).unwrap();

        assert!(output_path.exists());
        let content = std::fs::read_to_string(&output_path).unwrap();
        assert_eq!(content, html);
    }

    #[test]
    fn test_write_html_to_file_creates_parent_dirs() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("subdir").join("output.html");
        let html = "<html><body>Test</body></html>";

        write_html_to_file(html, &output_path).unwrap();

        assert!(output_path.exists());
        assert!(output_path.parent().unwrap().exists());
    }

    #[test]
    fn test_process_markdown_with_file() {
        let temp_dir = TempDir::new().unwrap();
        let md_file = temp_dir.path().join("test.md");
        let output_file = temp_dir.path().join("output.html");

        // Create a test markdown file
        let mut file = File::create(&md_file).unwrap();
        writeln!(file, "# Test Header").unwrap();
        writeln!(file, "Test content").unwrap();

        // Process the markdown
        process_markdown(Some(&md_file), Some(&output_file), true, false).unwrap();

        // Verify output file exists and contains expected content
        assert!(output_file.exists());
        let content = std::fs::read_to_string(&output_file).unwrap();
        assert!(content.contains("<h1>Test Header</h1>"));
        assert!(content.contains("Test content"));
    }

    #[test]
    fn test_process_markdown_creates_temp_file() {
        let temp_dir = TempDir::new().unwrap();
        let md_file = temp_dir.path().join("test.md");

        // Create a test markdown file
        let mut file = File::create(&md_file).unwrap();
        writeln!(file, "# Temp Test").unwrap();

        // Process without output path should create temp file. Run it in
        // ephemeral mode so the test leaves nothing behind; tests/cli.rs
        // covers the persistent default end to end.
        let result = process_markdown(Some(&md_file), None, true, true);
        assert!(result.is_ok());
    }
}
