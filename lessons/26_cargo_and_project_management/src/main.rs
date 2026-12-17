use cargo_and_project_management::{build_mode, format_package_slug, host_os};

fn main() {
    println!("== Lesson 26: Cargo and Project Management ==");
    println!("Build profile mode : {}", build_mode());
    println!("Target OS (cfg!)   : {}", host_os());
    println!(
        "Local crate slug   : {}",
        format_package_slug("Production Rust Backend Workspace")
    );
    #[cfg(feature = "pretty-banner")]
    println!(
        "Feature-gated check: {}",
        cargo_and_project_management::validate_or_fallback("RustVault 2026")
    );
    println!("\nRun with: cargo run -p cargo_and_project_management --features pretty-banner");
}
