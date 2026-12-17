//! domain.rs — the INNERMOST layer: pure types, no dependencies.
//!
//! Notice: ZERO `use` statements in this file. The domain knows nothing
//! about storage (store.rs), presentation (report.rs), or anything else.
//! That's this project's dependency rule — imports point inward, never
//! outward.

/// Priority levels — enums from Lesson 07, now `pub` so other modules
/// (and, via lib.rs's re-exports, the whole world) can use them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Priority {
    Low,
    Medium,
    High,
}

/// A task. Fields are PRIVATE — Rust's default (the opposite of many
/// languages). The struct's public face is its METHODS: you can read a
/// task's title, but you can't reach inside and rewrite it. Encapsulation
/// — the promise Lesson 06 made about "definition + methods = public face."
#[derive(Debug)]
pub struct Task {
    title: String,
    priority: Priority,
    done: bool,
}

impl Task {
    /// The only way to build a Task — the `new()` convention from Lesson 06.
    pub fn new(title: &str, priority: Priority) -> Self {
        Task {
            title: title.to_string(),
            priority,
            done: false,
        }
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    /// Priority is Copy, so we hand out VALUES, not borrows.
    pub fn priority(&self) -> Priority {
        self.priority
    }

    pub fn is_done(&self) -> bool {
        self.done
    }

    /// &mut self — change in place (Lesson 06). Idempotent: completing
    /// twice changes nothing the second time.
    pub fn complete(&mut self) {
        self.done = true;
    }
}
