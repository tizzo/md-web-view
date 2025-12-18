use anyhow::Result;
use clap::Parser;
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
    println!("{markdown}");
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
}
