# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 1.0.x   | :white_check_mark: |
| < 1.0   | :x:                |

## Reporting a Vulnerability

We take memory safety and security seriously across all **iron-forge** utilities. If you discover a vulnerability:

1. **Do not** open a public GitHub issue.
2. Report it privately via the **Security** tab advisories in this repository or via email at **`security@iron-forge.dev`**.
3. Include steps to reproduce and potential impact.

### Verification & Integrity
- Every release binary is compiled directly from source via GitHub Actions.
- Verify downloaded executables against the SHA-256 hashes published in `checksums.txt` on every release.
