<div align="center">
  <h1>🔒 Krab-Shred</h1>
  <p><b>Zero-dependency Rust CLI secure file shredder for permanent data erasure.</b></p>

  [![Download EXE](https://shields.io)](https://github.com/monteiro531/krab-shred/releases/download/v1.0.0/krab-shred.exe)
  [![Download MSI](https://shields.io)](https://github.com/monteiro531/krab-shred/releases/download/v1.0.0/krab-shred.-Setup.msi)
  [![Download PS1](https://shields.io)](https://github.com/monteiro531/krab-shred/releases/download/v1.0.0/install.ps1)

  ![Rust](https://shields.io)
  ![Dependencies](https://shields.io)
  [![License](https://shields.io)](https://github.com/monteiro531/krab-shred/blob/main/LICENSE)
</div>

---

### 📥 Quick Install (Windows)

* **Standalone Executable:** Download [`krab-shred.exe`](https://github.com/monteiro531/krab-shred/releases/download/v1.0.0/krab-shred.exe) and run it directly from any terminal.
* **PowerShell One-Liner:** Run in PowerShell to install and add `krab-shred` to your `PATH`:
  ```powershell
  irm https://github.com | iex
  ```

---

### 💻 Usage Examples

```bash
# Permanently overwrite and erase a file (default 3 passes)
krab-shred secret_keys.txt

# Erase a file with 7 custom overwrite passes
krab-shred database_dump.sql 7
```

---

### 🛡️ Security & Verification
- **Multi-Pass Overwrite:** Overwrites file sectors (`0x00`, `0xFF`, `0xAA`) and flushes buffers to disk (`sync_all`) before unlinking.
- **Zero External Dependencies:** Written 100% in Rust standard library (`std::fs`, `std::io`) with no third-party crates.
- **Reproducible CI Builds:** Automatically compiled on GitHub Actions with SHA-256 verification hashes in `checksums.txt`.

---

### 📄 License
Distributed under the MIT License. See [`LICENSE`](https://github.com/monteiro531/krab-shred/blob/main/LICENSE).
