use cargo_workspace_core::slugify;

pub fn build_mode() -> &'static str {
    if cfg!(debug_assertions) {
        "dev-debug"
    } else {
        "release-optimized"
    }
}

pub fn host_os() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "other"
    }
}

pub fn format_package_slug(title: &str) -> String {
    let slug = slugify(title);
    #[cfg(feature = "compact-output")]
    {
        format!("[compact] {slug}")
    }
    #[cfg(not(feature = "compact-output"))]
    {
        format!("slug={slug}")
    }
}

#[cfg(feature = "pretty-banner")]
pub fn validate_or_fallback(title: &str) -> String {
    let slug = slugify(title);
    match cargo_workspace_core::validate_slug(&slug) {
        Ok(valid) => format!("VALIDATED: {valid}"),
        Err(reason) => format!("INVALID ({reason})"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_dependency_and_feature_work() {
        let formatted = format_package_slug("Multi Crate Workspace");
        assert!(formatted.contains("multi-crate-workspace"));
    }

    #[test]
    fn detects_build_environment() {
        assert!(!build_mode().is_empty());
        assert!(!host_os().is_empty());
    }
}
