use std::env;
use std::path::PathBuf;
use std_deep_dive::{default_extension, inspect_file, list_files_with_ext, query_cargo_version};

fn main() {
    println!("== Lesson 35: Rust Standard Library Deep Dive ==");
    println!("Default ext (OnceLock/env): {}", default_extension());
    if let Ok(ver) = query_cargo_version() {
        println!("std::process::Command     : {ver}");
    }

    let target_dir = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("lessons/35_std_deep_dive/src"));

    match list_files_with_ext(&target_dir, "rs") {
        Ok(files) => {
            println!("Rust files in {}:", target_dir.display());
            for f in files {
                if let Ok(stats) = inspect_file(&target_dir.join(&f)) {
                    println!("  {f}: {} lines, {} bytes ({:?})", stats.lines, stats.bytes, stats.elapsed);
                }
            }
        }
        Err(err) => eprintln!("could not inspect {}: {err}", target_dir.display()),
    }
}
