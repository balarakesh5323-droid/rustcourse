use code_quality_and_tooling::{format_pipeline_report, workspace_quality_pipeline};

fn main() {
    println!("== Lesson 38: Rust Code Quality & Tooling ==");
    let checks = workspace_quality_pipeline();
    print!("{}", format_pipeline_report(&checks));
    println!("Security/Dependency extras:");
    println!("  cargo audit            # Advisory CVE scan via RustSec");
    println!("  cargo deny check       # License, duplicate, and ban enforcement");
    println!("  cargo tree -d          # Inspect duplicate transitive crate versions");
}
