use std::borrow::Borrow;
use std::fmt;

/// Core plugin/adapter trait using associated types (`type Output`) and a supertrait (`fmt::Debug`).
pub trait Plugin: fmt::Debug {
    fn name(&self) -> &str;
    fn run(&self, input: &str) -> Result<String, AdapterError>;
}

/// Supertrait extending `Plugin` with priority metadata + default implementation.
pub trait PrioritizedPlugin: Plugin {
    fn priority(&self) -> u8 {
        10
    }
}

/// Generic pipeline adapter using associated Input/Output types.
pub trait DataAdapter {
    type Input;
    type Output;
    fn adapt(&self, input: Self::Input) -> Result<Self::Output, AdapterError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterError(pub String);

impl fmt::Display for AdapterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for AdapterError {}

/// Blanket implementation: every type implementing `fmt::Display` automatically gets `.audit_tag()`.
pub trait AuditTag {
    fn audit_tag(&self) -> String;
}

impl<T: fmt::Display> AuditTag for T {
    fn audit_tag(&self) -> String {
        format!("[audit:{self}]")
    }
}

/// Newtype wrapper solving the orphan rule so we can implement `fmt::Display` for `Vec<String>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagList(pub Vec<String>);

impl fmt::Display for TagList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.join(", "))
    }
}

/// Validated port wrapper demonstrating `TryFrom<u16>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NonZeroPort(u16);

impl NonZeroPort {
    pub fn get(self) -> u16 {
        self.0
    }
}

impl TryFrom<u16> for NonZeroPort {
    type Error = AdapterError;
    fn try_from(value: u16) -> Result<Self, Self::Error> {
        if value == 0 {
            Err(AdapterError("port cannot be 0".into()))
        } else {
            Ok(Self(value))
        }
    }
}

#[derive(Debug)]
pub struct TrimUppercasePlugin;

impl Plugin for TrimUppercasePlugin {
    fn name(&self) -> &str {
        "trim-uppercase"
    }
    fn run(&self, input: &str) -> Result<String, AdapterError> {
        Ok(input.trim().to_ascii_uppercase())
    }
}
impl PrioritizedPlugin for TrimUppercasePlugin {
    fn priority(&self) -> u8 {
        1
    }
}

#[derive(Debug)]
pub struct PrefixPlugin {
    prefix: String,
}

impl PrefixPlugin {
    pub fn new(prefix: impl Into<String>) -> Self {
        Self { prefix: prefix.into() }
    }
}

impl Plugin for PrefixPlugin {
    fn name(&self) -> &str {
        "prefix"
    }
    fn run(&self, input: &str) -> Result<String, AdapterError> {
        Ok(format!("{}{input}", self.prefix))
    }
}
impl PrioritizedPlugin for PrefixPlugin {}

/// Dynamic dispatch registry over `Box<dyn PrioritizedPlugin>`.
#[derive(Default)]
pub struct PluginRegistry {
    plugins: Vec<Box<dyn PrioritizedPlugin>>,
}

impl PluginRegistry {
    pub fn register(&mut self, plugin: impl PrioritizedPlugin + 'static) {
        self.plugins.push(Box::new(plugin));
        self.plugins.sort_by_key(|p| p.priority());
    }

    pub fn execute_pipeline(&self, initial: impl AsRef<str>) -> Result<String, AdapterError> {
        let mut current = initial.as_ref().to_owned();
        for p in &self.plugins {
            current = p.run(&current)?;
        }
        Ok(current)
    }
}

/// Higher-ranked trait bound (`for<'a>`): validator must accept ANY borrowed `&'a str` lifetime.
pub fn validate_all<F>(items: &[String], check: F) -> bool
where
    F: for<'a> Fn(&'a str) -> bool,
{
    items.iter().all(|s| check(s.borrow()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dynamic_plugin_pipeline_executes_by_priority() {
        let mut reg = PluginRegistry::default();
        reg.register(PrefixPlugin::new("srv:"));
        reg.register(TrimUppercasePlugin);
        let out = reg.execute_pipeline("  rust  ").expect("pipeline");
        assert_eq!(out, "srv:RUST");
    }

    #[test]
    fn blanket_impl_newtype_and_try_from() {
        let tags = TagList(vec!["axum".into(), "sqlx".into()]);
        assert_eq!(tags.audit_tag(), "[audit:axum, sqlx]");
        assert!(NonZeroPort::try_from(0).is_err());
        assert_eq!(NonZeroPort::try_from(8080).map(|p| p.get()), Ok(8080));
    }

    #[test]
    fn hrtb_validator_works_across_short_lifetimes() {
        let items = vec!["alpha".to_string(), "beta".to_string()];
        assert!(validate_all(&items, |s| !s.is_empty()));
    }
}
