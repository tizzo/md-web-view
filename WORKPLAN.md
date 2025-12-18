# Work Plan: Markdown Web Viewer

## Phase 1: Project Setup
- [x] Create CLAUDE.md documentation
- [x] Create work plan
- [ ] Initialize Rust project with cargo
- [ ] Add dependencies to Cargo.toml
- [ ] Create initial README

## Phase 2: Input Handling (TDD)
- [ ] Write tests for reading markdown from file
- [ ] Implement file reading functionality
- [ ] Write tests for reading markdown from stdin
- [ ] Implement stdin reading functionality
- [ ] Run tests, clippy, fmt and commit

## Phase 3: Temp Directory Management (TDD)
- [ ] Write tests for temp directory creation
- [ ] Implement platform-independent temp directory creation
- [ ] Write tests for HTML file creation in temp directory
- [ ] Implement HTML file writing
- [ ] Run tests, clippy, fmt and commit

## Phase 4: Markdown to HTML Conversion (TDD)
- [ ] Write tests for basic markdown conversion
- [ ] Implement basic markdown to HTML using pulldown-cmark
- [ ] Write tests for extended markdown (tables, strikethrough, etc.)
- [ ] Configure pulldown-cmark for extended syntax
- [ ] Run tests, clippy, fmt and commit

## Phase 5: HTML Template & Styling (TDD)
- [ ] Write tests for HTML template generation
- [ ] Create HTML template with Pico CSS CDN link
- [ ] Write tests for proper HTML structure (head, body, etc.)
- [ ] Implement complete HTML document generation
- [ ] Run tests, clippy, fmt and commit

## Phase 6: Browser Integration
- [ ] Write tests for browser command generation
- [ ] Implement platform-specific browser opening (macOS `open`)
- [ ] Add error handling for browser opening failures
- [ ] Run tests, clippy, fmt and commit

## Phase 7: Integration & Polish
- [ ] Write end-to-end integration tests
- [ ] Test with various markdown samples
- [ ] Add CLI help text and usage examples
- [ ] Update README with complete usage instructions
- [ ] Final test, clippy, fmt and commit

## Phase 8: Documentation & Cleanup
- [ ] Add inline documentation
- [ ] Generate cargo docs
- [ ] Add examples to README
- [ ] Final review and polish
