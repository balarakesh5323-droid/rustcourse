use macros::{Invoice, TenantKey, TypeName, string_map, tagged_operation};

fn main() {
    println!("== Lesson 33: Macros in Rust ==");
    let cfg = string_map! {
        "mode" => "release",
        "workers" => 4,
    };
    println!("macro_rules! string_map! -> {cfg:?}");

    let invoice = Invoice { id: TenantKey(42) };
    println!("Custom #[derive(TypeName)] -> {}", invoice.type_name());
    println!("Function-like ident_str!   -> {}", tagged_operation());
}
