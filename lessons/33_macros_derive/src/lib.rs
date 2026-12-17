use proc_macro::{TokenStream, TokenTree};

/// Custom `#[derive(TypeName)]` procedural macro implemented directly on `proc_macro::TokenStream`.
#[proc_macro_derive(TypeName)]
pub fn derive_type_name(input: TokenStream) -> TokenStream {
    let mut tokens = input.into_iter().peekable();
    let mut found_keyword = false;
    let mut type_ident = None;

    for tok in tokens.by_ref() {
        if let TokenTree::Ident(ident) = tok {
            let s = ident.to_string();
            if found_keyword {
                type_ident = Some(s);
                break;
            }
            if s == "struct" || s == "enum" {
                found_keyword = true;
            }
        }
    }

    let name = type_ident.expect("#[derive(TypeName)] only supports structs and enums");
    let generated = format!(
        "impl TypeName for {name} {{ fn type_name(&self) -> &'static str {{ \"{name}\" }} }}"
    );
    generated.parse().expect("valid generated impl")
}

/// Attribute macro demonstrating transforming/tagging a function item.
#[proc_macro_attribute]
pub fn audit_log(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

/// Function-like procedural macro turning an identifier into a validated `&'static str` at compile time.
#[proc_macro]
pub fn ident_str(input: TokenStream) -> TokenStream {
    let mut iter = input.into_iter();
    match (iter.next(), iter.next()) {
        (Some(TokenTree::Ident(ident)), None) => format!("\"{ident}\"").parse().unwrap(),
        _ => "compile_error!(\"ident_str! expects a single identifier\")".parse().unwrap(),
    }
}
