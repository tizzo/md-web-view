use anyhow::Result;
use clap::Parser;
use pulldown_cmark::{html, Options, Parser as MdParser};
use std::io::{self, Read};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "md-web-view")]
#[command(about = "Convert markdown to HTML and open in browser", long_about = None)]
struct Args {
    /// Markdown file path (if not provided, reads from stdin)
    file: Option<PathBuf>,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let markdown = read_markdown(args.file.as_deref())?;
    let html = markdown_to_html(&markdown);
    println!("{html}");
    Ok(())
}

/// Read markdown content from file or stdin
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

/// Convert markdown to HTML with extended syntax support
fn markdown_to_html(markdown: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_FOOTNOTES);

    let parser = MdParser::new_ext(markdown, options);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    html_output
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
}
