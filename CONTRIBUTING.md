# Contributing to TexCraft

Thank you for your interest in contributing! This document explains how to contribute safely and effectively.

## Security First

**All contributions are reviewed for security before merging.** We take the safety of our users seriously.

### What We Check

- No malicious code, backdoors, or data exfiltration
- No unnecessary network requests
- No collection of user data
- Dependencies are from trusted sources
- Code does what it claims to do

### Automatic Rejection

Pull requests will be **automatically rejected** if they:

- Add network calls without clear justification
- Introduce obfuscated or minified code
- Add dependencies with known vulnerabilities
- Attempt to access files outside the project scope
- Include any form of telemetry or tracking

## How to Contribute

### 1. Fork the Repository

Click "Fork" on GitHub to create your own copy.

### 2. Create a Branch

```bash
git checkout -b feature/your-feature-name
```

### 3. Make Your Changes

- Write clear, readable code
- Add tests for new functionality
- Update documentation if needed

### 4. Test Locally

```bash
cargo build
cargo test
```

### 5. Submit a Pull Request

- Fill out the PR template completely
- Describe what your changes do and why
- Be responsive to review feedback

## Code Style

- Follow Rust conventions
- Use `cargo fmt` before committing
- Run `cargo clippy` and fix warnings
- Keep functions small and focused
- Add comments for complex logic

## What We're Looking For

We welcome contributions that:

- Fix bugs
- Add new statistical analysis templates
- Support additional journals
- Improve documentation
- Enhance the user interface
- Improve error messages

## Questions?

Open an issue with the "question" label.
