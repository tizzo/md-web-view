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
