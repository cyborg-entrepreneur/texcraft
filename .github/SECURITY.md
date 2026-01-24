# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

If you discover a security vulnerability, please report it privately:

1. **Do NOT** open a public issue
2. Email the maintainer or use GitHub's private vulnerability reporting
3. Include details about the vulnerability and steps to reproduce

We will respond within 48 hours and work with you to address the issue.

## Security Measures

This repository implements the following security measures:

- **Branch protection**: All changes to `main` require pull request review by the owner
- **Signed commits**: Encouraged for all contributors
- **Automated scanning**: Dependencies and code are scanned for vulnerabilities
- **Code review**: All contributions are manually reviewed before merging

## For Users

- **Always download from official sources**: Only download TexCraft from this GitHub repository's Releases page
- **Verify checksums**: Release binaries include SHA256 checksums for verification
- **Report suspicious activity**: If you notice anything unusual, please report it

## Dependencies

We regularly update dependencies to patch known vulnerabilities. The CI pipeline includes:
- `cargo audit` for Rust dependency vulnerabilities
- Dependabot for automated security updates
