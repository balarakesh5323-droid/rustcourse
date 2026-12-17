use advanced_lifetimes::{BorrowedParser, ParserConfig, count_matching_keys, pick_with_fallback};

fn main() {
    println!("== Lesson 31: Advanced Lifetimes & Borrowing ==");
    let raw = "service=auth | mode=strict | port=8080";
    let cfg = ParserConfig {
        pair_sep: "|",
        kv_sep: "=",
    };
    let parser = BorrowedParser::new(raw, cfg);
    let records = parser.parse_records();
    println!("Zero-copy records: {records:?}");
    println!(
        "Keys matching len==4: {}",
        count_matching_keys(&records, |k| k.len() == 4)
    );
    println!("Outlives fallback: {}", pick_with_fallback(None, "fallback-static"));
}
