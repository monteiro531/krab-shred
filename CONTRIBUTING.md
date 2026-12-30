# Contributing to iron-forge Tools

Thank you for your interest in contributing to **iron-forge**!

## Building & Testing Locally

1. **Fork** the repository and create a new branch from `main`:
   ```bash
   git checkout -b feature/your-feature-name
   ```
2. **Run the Rust test suite:**
   ```bash
   cargo test --verbose
   ```
3. **Check formatting and lints:**
   ```bash
   cargo fmt --check
   cargo clippy -- -D warnings
   ```
4. Submit a **Pull Request** with a clear description of your changes.
