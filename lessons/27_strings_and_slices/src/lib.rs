use std::borrow::Cow;
use std::fmt::Write;

/// Truncates a UTF-8 string cleanly at at most `max_chars` Unicode scalar values
/// without ever panicking or splitting a multi-byte character.
pub fn safe_truncate_chars(s: &str, max_chars: usize) -> &str {
    match s.char_indices().nth(max_chars) {
        Some((byte_idx, _)) => &s[..byte_idx],
        None => s,
    }
}

/// Normalizes whitespace only when necessary, returning `Cow::Borrowed`
/// when the input already has no leading/trailing or repeated ASCII whitespace.
pub fn collapse_whitespace(input: &str) -> Cow<'_, str> {
    let trimmed = input.trim();
    let needs_collapse = trimmed.len() != input.len()
        || trimmed.contains("  ")
        || trimmed.contains('\t')
        || trimmed.contains('\n');
    if !needs_collapse {
        return Cow::Borrowed(input);
    }

    let mut out = String::with_capacity(trimmed.len());
    for (idx, word) in trimmed.split_whitespace().enumerate() {
        if idx > 0 {
            out.push(' ');
        }
        out.push_str(word);
    }
    Cow::Owned(out)
}

/// Formats key=value pairs into a single pre-allocated buffer using `std::fmt::Write`
/// rather than creating intermediate `String`s with `format!`.
pub fn format_log_fields(fields: &[(&str, &str)]) -> String {
    let est = fields.iter().map(|(k, v)| k.len() + v.len() + 2).sum();
    let mut buf = String::with_capacity(est);
    for (idx, (k, v)) in fields.iter().enumerate() {
        if idx > 0 {
            buf.push(' ');
        }
        // Writing to `String` via `std::fmt::Write` is infallible (`Ok(())`).
        let _ = write!(buf, "{k}={v}");
    }
    buf
}

/// Computes moving averages over a `&[f64]` slice using `.windows(window_size)`.
pub fn moving_average(samples: &[f64], window_size: usize) -> Vec<f64> {
    if window_size == 0 || samples.len() < window_size {
        return Vec::new();
    }
    samples
        .windows(window_size)
        .map(|w| w.iter().sum::<f64>() / window_size as f64)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncates_multi_byte_utf8_safely() {
        let text = "café🦀rust";
        assert_eq!(safe_truncate_chars(text, 4), "café");
        assert_eq!(safe_truncate_chars(text, 5), "café🦀");
        assert_eq!(safe_truncate_chars(text, 50), text);
    }

    #[test]
    fn cow_borrows_clean_strings_and_allocates_dirty_ones() {
        assert!(matches!(collapse_whitespace("clean_slug"), Cow::Borrowed("clean_slug")));
        let dirty = collapse_whitespace("  hello   world\t! ");
        assert_eq!(dirty.as_ref(), "hello world !");
        assert!(matches!(dirty, Cow::Owned(_)));
    }

    #[test]
    fn write_formats_without_intermediate_strings() {
        let line = format_log_fields(&[("method", "GET"), ("status", "200")]);
        assert_eq!(line, "method=GET status=200");
    }

    #[test]
    fn slice_windows_moving_average() {
        let avg = moving_average(&[2.0, 4.0, 6.0, 8.0], 2);
        assert_eq!(avg, vec![3.0, 5.0, 7.0]);
        assert!(moving_average(&[1.0], 3).is_empty());
        assert!(moving_average(&[1.0, 2.0], 0).is_empty());
    }
}
