use std::env;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileStats {
    pub path: String,
    pub lines: usize,
    pub bytes: u64,
    pub elapsed: Duration,
}

static DEFAULT_EXT: OnceLock<String> = OnceLock::new();

pub fn default_extension() -> &'static str {
    DEFAULT_EXT.get_or_init(|| env::var("RUSTVAULT_EXT").unwrap_or_else(|_| "rs".to_string()))
}

/// Counts lines and bytes using buffered `io::BufReader` so large files don't buffer wholly in RAM.
pub fn inspect_file(path: &Path) -> io::Result<FileStats> {
    let start = Instant::now();
    let meta = fs::metadata(path)?;
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut lines = 0usize;
    for line in reader.lines() {
        let _ = line?;
        lines += 1;
    }
    Ok(FileStats {
        path: path.display().to_string(),
        lines,
        bytes: meta.len(),
        elapsed: start.elapsed(),
    })
}

/// Lists immediate files in `dir` matching `ext`, sorted deterministically.
pub fn list_files_with_ext(dir: &Path, ext: &str) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let p = entry.path();
        if p.is_file() && p.extension().and_then(|e| e.to_str()) == Some(ext)
            && let Some(name) = p.file_name().and_then(|n| n.to_str())
        {
            names.push(name.to_string());
        }
    }
    names.sort();
    Ok(names)
}

/// Runs `cargo --version` via `std::process::Command` without shell injection.
pub fn query_cargo_version() -> io::Result<String> {
    let out = Command::new("cargo").arg("--version").output()?;
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inspects_temp_file_and_lists_extension() {
        let dir = env::temp_dir().join(format!("rustvault-std-test-{}", std::process::id()));
        fs::create_dir_all(&dir).expect("mkdir");
        let rs_file = dir.join("sample.rs");
        let txt_file = dir.join("ignore.txt");
        fs::write(&rs_file, "fn a() {}\nfn b() {}\n").expect("write rs");
        fs::write(&txt_file, "ignore\n").expect("write txt");

        let stats = inspect_file(&rs_file).expect("inspect");
        assert_eq!(stats.lines, 2);
        assert!(stats.bytes >= 20);

        let found = list_files_with_ext(&dir, "rs").expect("list");
        assert_eq!(found, vec!["sample.rs"]);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn process_command_runs_safely() {
        let ver = query_cargo_version().expect("cargo --version");
        assert!(ver.starts_with("cargo "));
    }
}
