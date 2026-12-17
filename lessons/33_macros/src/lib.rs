pub use macros_derive::{TypeName, audit_log, ident_str};

pub trait TypeName {
    fn type_name(&self) -> &'static str;
}

/// Declarative macro using repetition (`$(...),*`) and `expr` fragment specifiers.
#[macro_export]
macro_rules! string_map {
    ($($key:expr => $val:expr),* $(,)?) => {{
        let mut map = ::std::collections::BTreeMap::new();
        $(
            map.insert($key.to_string(), $val.to_string());
        )*
        map
    }};
}

/// Declarative macro demonstrating hygiene: its internal `elapsed_label` variable
/// never collides with variables in the caller's scope.
#[macro_export]
macro_rules! assert_contains {
    ($haystack:expr, $needle:expr) => {{
        let haystack_ref = &$haystack;
        let needle_ref = &$needle;
        assert!(
            haystack_ref.contains(needle_ref),
            "expected {:?} to contain {:?}",
            haystack_ref,
            needle_ref
        );
    }};
}

/// Declarative macro generating typed newtype wrappers (`ident` + `ty` fragments).
#[macro_export]
macro_rules! define_id {
    ($name:ident, $inner:ty) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name(pub $inner);
    };
}

define_id!(TenantKey, u64);

#[derive(Debug, TypeName)]
pub struct Invoice {
    pub id: TenantKey,
}

#[audit_log]
pub fn tagged_operation() -> &'static str {
    ident_str!(invoice_created)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declarative_macros_work_with_hygiene() {
        let map = string_map! {
            "host" => "localhost",
            "port" => 3000,
        };
        assert_eq!(map.get("port").map(String::as_str), Some("3000"));
        assert_contains!("rust macros are hygienic", "hygienic");

        let key = TenantKey(7);
        assert_eq!(key.0, 7);
    }

    #[test]
    fn procedural_derive_attr_and_fn_macros_work() {
        let inv = Invoice { id: TenantKey(1) };
        assert_eq!(inv.type_name(), "Invoice");
        assert_eq!(tagged_operation(), "invoice_created");
    }
}
