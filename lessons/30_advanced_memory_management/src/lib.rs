use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ops::{Deref, DerefMut};
use std::rc::{Rc, Weak};
use std::sync::{Arc, RwLock};

/// Demonstrates both `Deref` and `DerefMut` on a smart wrapper.
pub struct MetricBox<T> {
    value: T,
    writes: Cell<usize>,
}

impl<T> MetricBox<T> {
    pub fn new(value: T) -> Self {
        Self {
            value,
            writes: Cell::new(0),
        }
    }

    pub fn write_count(&self) -> usize {
        self.writes.get()
    }
}

impl<T> Deref for MetricBox<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<T> DerefMut for MetricBox<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.writes.set(self.writes.get() + 1);
        &mut self.value
    }
}

/// Breaks `Rc` reference cycles between parent and child nodes using `Weak<RefCell<Node>>`.
#[derive(Debug)]
pub struct TreeNode {
    pub name: String,
    pub parent: RefCell<Weak<TreeNode>>,
    pub children: RefCell<Vec<Rc<TreeNode>>>,
}

impl TreeNode {
    pub fn new(name: impl Into<String>) -> Rc<Self> {
        Rc::new(Self {
            name: name.into(),
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }

    pub fn add_child(parent: &Rc<Self>, child: &Rc<Self>) {
        *child.parent.borrow_mut() = Rc::downgrade(parent);
        parent.children.borrow_mut().push(Rc::clone(child));
    }
}

/// Tracks deterministic drop order (locals drop in LIFO reverse order).
pub struct DropSpy<'a> {
    label: &'static str,
    log: &'a RefCell<Vec<&'static str>>,
}

impl<'a> DropSpy<'a> {
    pub fn new(label: &'static str, log: &'a RefCell<Vec<&'static str>>) -> Self {
        Self { label, log }
    }
}

impl Drop for DropSpy<'_> {
    fn drop(&mut self) {
        self.log.borrow_mut().push(self.label);
    }
}

/// Shared read-heavy in-memory cache using `Arc<RwLock<HashMap<String, String>>>`.
#[derive(Clone, Default)]
pub struct SharedCache {
    inner: Arc<RwLock<HashMap<String, String>>>,
}

impl SharedCache {
    pub fn set(&self, key: impl Into<String>, val: impl Into<String>) {
        let mut guard = self.inner.write().unwrap_or_else(|p| p.into_inner());
        guard.insert(key.into(), val.into());
    }

    pub fn get(&self, key: &str) -> Option<String> {
        let guard = self.inner.read().unwrap_or_else(|p| p.into_inner());
        guard.get(key).cloned()
    }

    /// Returns borrowed default via `Cow::Borrowed` on miss, or `Cow::Owned` on hit.
    pub fn get_or_default<'a>(&self, key: &str, fallback: &'a str) -> Cow<'a, str> {
        match self.get(key) {
            Some(v) => Cow::Owned(v),
            None => Cow::Borrowed(fallback),
        }
    }

    pub fn len(&self) -> usize {
        self.inner.read().unwrap_or_else(|p| p.into_inner()).len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drop_order_is_lifo_for_locals() {
        let log = RefCell::new(Vec::new());
        {
            let _first = DropSpy::new("first", &log);
            let _second = DropSpy::new("second", &log);
        }
        assert_eq!(*log.borrow(), vec!["second", "first"]);
    }

    #[test]
    fn weak_parent_prevents_reference_cycle_leak() {
        let root = TreeNode::new("root");
        let leaf = TreeNode::new("leaf");
        TreeNode::add_child(&root, &leaf);
        assert_eq!(Rc::strong_count(&root), 1);
        assert_eq!(Rc::weak_count(&root), 1);
        assert_eq!(leaf.parent.borrow().upgrade().map(|p| p.name.clone()), Some("root".into()));
        drop(root);
        assert!(leaf.parent.borrow().upgrade().is_none());
    }

    #[test]
    fn deref_mut_and_shared_cache_work() {
        let mut mb = MetricBox::new(String::from("rust"));
        mb.push_str("vault");
        assert_eq!(&*mb, "rustvault");
        assert_eq!(mb.write_count(), 1);

        let cache = SharedCache::default();
        assert!(matches!(cache.get_or_default("missing", "none"), Cow::Borrowed("none")));
        cache.set("lang", "rust");
        assert_eq!(cache.get_or_default("lang", "none").as_ref(), "rust");
    }
}
