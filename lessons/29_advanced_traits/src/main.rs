use advanced_traits::{AuditTag, NonZeroPort, PluginRegistry, PrefixPlugin, TagList, TrimUppercasePlugin, validate_all};

fn main() {
    println!("== Lesson 29: Advanced Traits and Type System ==");

    let mut registry = PluginRegistry::default();
    registry.register(PrefixPlugin::new("prod:"));
    registry.register(TrimUppercasePlugin);

    let out = registry.execute_pipeline("  hello traits  ").expect("pipeline ok");
    println!("Plugin pipeline output : {out}");

    let tags = TagList(vec!["traits".into(), "hrtb".into()]);
    println!("Blanket + orphan wrap  : {}", tags.audit_tag());

    let port = NonZeroPort::try_from(3000).expect("valid port");
    println!("TryFrom validated port : {}", port.get());

    let valid = validate_all(&["ok".into(), "rust".into()], |s| s.len() >= 2);
    println!("HRTB validate_all      : {valid}");
}
