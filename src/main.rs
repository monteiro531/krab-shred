use std::env;
use std::fs::{self, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::Path;

fn shred_file(path_str: &str, passes: usize) -> Result<(), String> {
    let path = Path::new(path_str);
    if !path.exists() || !path.is_file() {
        return Err(format!("Target '{}' is not a valid file.", path_str));
    }

    let metadata = fs::metadata(path).map_err(|e| e.to_string())?;
    let file_len = metadata.len() as usize;

    let mut file = OpenOptions::new()
        .write(true)
        .open(path)
        .map_err(|e| format!("Failed to open file: {}", e))?;

    for pass in 1..=passes {
        let pattern: u8 = match pass % 3 {
            1 => 0x00,
            2 => 0xFF,
            _ => 0xAA,
        };
        let buffer = vec![pattern; file_len];
        file.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
        file.write_all(&buffer).map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        println!("  [*] Pass {}/{}: Overwrote {} bytes with 0x{:02X}", pass, passes, file_len, pattern);
    }

    drop(file);
    fs::remove_file(path).map_err(|e| format!("Failed to unlink file: {}", e))?;
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 || args[1] == "--help" || args[1] == "-h" {
        println!("KRAB-SHRED v1.0.0 [Rust Secure File Eraser]");
        println!("Usage: krab-shred <file_path> [passes]");
        return;
    }

    let target = &args[1];
    let passes: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(3);

    println!("[!] Shredding '{}' with {} overwrite passes...", target, passes);
    match shred_file(target, passes) {
        Ok(_) => println!("[✔] File permanently erased."),
        Err(e) => {
            eprintln!("[✖] Error: {}", e);
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shred_temp_file() {
        let temp_path = "test_secret_payload.tmp";
        fs::write(temp_path, b"sensitive_data_12345").unwrap();
        assert!(shred_file(temp_path, 3).is_ok());
        assert!(!Path::new(temp_path).exists());
    }
}
