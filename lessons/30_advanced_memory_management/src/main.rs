use std::cell::RefCell;
use std::rc::Rc;
use advanced_memory_management::{DropSpy, MetricBox, SharedCache, TreeNode};

fn main() {
    println!("== Lesson 30: Advanced Memory Management ==");

    let log = RefCell::new(Vec::new());
    {
        let _a = DropSpy::new("first-created", &log);
        let _b = DropSpy::new("second-created", &log);
    }
    println!("LIFO drop order : {:?}", *log.borrow());

    let mut boxed = MetricBox::new(vec![1, 2]);
    boxed.push(3);
    println!("DerefMut writes : {}, vec={:?}", boxed.write_count(), *boxed);

    let root = TreeNode::new("root");
    let child = TreeNode::new("child");
    TreeNode::add_child(&root, &child);
    println!("Root strong/weak: {}/{}", Rc::strong_count(&root), Rc::weak_count(&root));

    let cache = SharedCache::default();
    cache.set("env", "production");
    println!("Cache lookup    : {:?}, miss={:?}", cache.get("env"), cache.get_or_default("absent", "default"));
}
