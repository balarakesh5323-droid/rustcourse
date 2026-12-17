use strings_and_slices::{collapse_whitespace, format_log_fields, moving_average, safe_truncate_chars};

fn main() {
    println!("== Lesson 27: Strings, Slices and References in Depth ==");

    let mut buf = String::with_capacity(32);
    println!("initial len={}, cap={}", buf.len(), buf.capacity());
    buf.push_str("café🦀rust");
    println!("after push len={} bytes, chars={}, cap={}", buf.len(), buf.chars().count(), buf.capacity());

    println!("safe_truncate_chars(5) = {:?}", safe_truncate_chars(&buf, 5));
    println!("collapse clean        = {:?}", collapse_whitespace("already-clean"));
    println!("collapse messy        = {:?}", collapse_whitespace("  extra   spaces\n"));
    println!("write! log line       = {:?}", format_log_fields(&[("tenant", "acme"), ("ok", "true")]));
    println!("moving_average(w=2)   = {:?}", moving_average(&[10.0, 20.0, 30.0, 40.0], 2));
}
