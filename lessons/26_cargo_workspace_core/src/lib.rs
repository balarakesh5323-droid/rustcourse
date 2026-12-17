/// Shared library crate inside the Cargo workspace.
/// Demonstrates exposing a local crate with optional Cargo features.

pub fn slugify(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_dash = false;
    for ch in input.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    if out.ends_with('-') {
        out.pop();
    }
    out
}

#[cfg(feature = "strict-slugs")]
pub fn validate_slug(slug: &str) -> Result<&str, &'static str> {
    if slug.is_empty() || slug.len() > 64 {
        return Err("slug length must be 1..=64");
    }
    if !slug.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') {
        return Err("slug may only contain lowercase ASCII, digits, or '-'");
    }
    Ok(slug)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugifies_titles_cleanly() {
        assert_eq!(slugify("  Cargo Workspaces & Features! "), "cargo-workspaces-features");
        assert_eq!(slugify("Rust 2024"), "rust-2024");
    }
}
