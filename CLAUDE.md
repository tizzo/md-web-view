# CLAUDE.md

## Project Overview
A Rust CLI tool that converts Markdown to styled HTML and opens it in the default browser.

## Development Session Notes

### Session 1 - Initial Setup (2025-12-18)

**Requirements:**
1. Accept markdown input via stdin or file path argument
2. Create platform-independent temporary directory
3. Convert markdown to HTML with extended syntax support (tables, etc.)
4. Inject Pico CSS for styling
5. Open resulting HTML in default browser using `open` command

**Development Approach:**
- Test-Driven Development (TDD)
- Follow `cargo fmt` standards
- Run `cargo test`, `cargo clippy`, and `cargo fmt` before each commit
- Never commit failing tests or unlinted code
- Make small, incremental commits
- Maintain documentation (README, work plan) throughout development

**Git Commit Guidelines:**
- NEVER attribute commits to Claude or add Co-Authored-By: Claude
- Write commit messages that explain WHY the changes were made, not just WHAT was done
- Focus on the reasoning and purpose behind the changes
- Commit messages should help future developers understand the decision-making process

**Pre-Commit Checklist:**
Before every commit, must run in order:
1. `cargo test` - All tests must pass
2. `cargo clippy -- -D warnings` - No clippy warnings allowed
3. `cargo fmt` - Code must be formatted
Only commit after all three checks pass successfully

**Target Platform:**
- Primary: macOS
- Goal: Platform-independent where possible

**Key Dependencies:**
- `clap` - CLI argument parsing
- `pulldown-cmark` - Markdown to HTML conversion with extended syntax
- `tempfile` - Platform-independent temporary file/directory handling
- `anyhow` - Ergonomic error handling

**Implementation Summary:**

The project was completed successfully using strict TDD methodology:

1. **Input Handling** - Implemented dual input support (file/stdin) with tests
2. **Markdown Conversion** - Added pulldown-cmark with all extended features enabled (tables, strikethrough, task lists, footnotes)
3. **HTML Template** - Created complete HTML5 document with Pico CSS v2 via CDN
4. **Temp File Management** - Used tempfile crate for cross-platform temporary file handling with automatic cleanup
5. **Browser Integration** - Platform-specific commands (open/xdg-open/cmd) with 3-second delay to ensure file accessibility

**Test Coverage:**
- 16 unit tests covering all major functionality
- Tests for file I/O, markdown conversion, HTML generation, temp file handling
- All tests passing with zero clippy warnings

**Commits Made:**
1. Initial project setup (infrastructure and input handling)
2. Markdown to HTML conversion with extended syntax
3. HTML document template with Pico CSS styling
4. Platform-independent temp file handling
5. Cross-platform browser opening
6. Comprehensive README documentation

**Manual Testing:**
- ✅ File input: Tested with test.md and README.md
- ✅ Stdin input: Tested with echo and pipe
- ✅ Browser opening: Successfully opens in default browser on macOS
- ✅ All markdown features render correctly with Pico CSS styling

**Project Status:** Complete and functional. All requirements met.
