#![warn(clippy::all, rustdoc::broken_intra_doc_links)]

//! Quality-check pipeline concepts and crate-level lint demonstrations.

/// Represents a single automated quality gate in a Rust CI pipeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QualityCheck {
    pub name: &'static str,
    pub program: &'static str,
    pub args: &'static [&'static str],
}

/// Returns the canonical quality-gate sequence for a Cargo workspace.
pub fn workspace_quality_pipeline() -> Vec<QualityCheck> {
    vec![
        QualityCheck {
            name: "Formatting",
            program: "cargo",
            args: &["fmt", "--all", "--", "--check"],
        },
        QualityCheck {
            name: "Clippy Lints",
            program: "cargo",
            args: &["clippy", "--workspace", "--all-targets", "--", "-D", "warnings"],
        },
        QualityCheck {
            name: "Unit & Integration Tests",
            program: "cargo",
            args: &["test", "--workspace"],
        },
        QualityCheck {
            name: "Documentation Build",
            program: "cargo",
            args: &["doc", "--workspace", "--no-deps"],
        },
    ]
}

/// Formats a clean human-readable pipeline summary without Clippy warnings.
pub fn format_pipeline_report(checks: &[QualityCheck]) -> String {
    let mut out = String::new();
    for (idx, chk) in checks.iter().enumerate() {
        out.push_str(&format!(
            "{}. {}: {} {}\n",
            idx + 1,
            chk.name,
            chk.program,
            chk.args.join(" ")
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipeline_includes_fmt_clippy_test_and_doc() {
        let checks = workspace_quality_pipeline();
        assert_eq!(checks.len(), 4);
        let report = format_pipeline_report(&checks);
        assert!(report.contains("cargo fmt"));
        assert!(report.contains("cargo clippy"));
        assert!(report.contains("cargo test"));
        assert!(report.contains("cargo doc"));
    }
}
