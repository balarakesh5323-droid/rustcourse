//! store.rs — the MIDDLE layer: storage + business logic.
//!
//! Imports point INWARD: this module uses domain types and nothing else.
//! The internal Vec is private — callers reach the data only through
//! these methods. Swap the internals (Vec -> something else) and NOT ONE
//! LINE outside this file changes. That's the payoff of layering.

use crate::domain::{Priority, Task};
// ^ `crate::` = absolute path from the crate root (lib.rs).
//   `super::` (= "parent module") would also work here — from a
//   top-level module, the parent IS the crate root. Nested modules use
//   `super::` constantly.

/// In-memory task store — the Vec<User> from Lessons 05/09, now sealed
/// behind a module boundary. `tasks` is PRIVATE: the only way in is `add`.
#[derive(Debug, Default)]
pub struct TaskStore {
    tasks: Vec<Task>,
}

impl TaskStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, task: Task) {
        self.tasks.push(task);
    }

    /// Validate, don't panic (Lessons 06/08): bad index -> false.
    pub fn complete(&mut self, index: usize) -> bool {
        match self.tasks.get_mut(index) {
            Some(task) => {
                task.complete();
                true
            }
            None => false,
        }
    }

    /// Borrow out — Option from Lesson 07, straight through the boundary.
    pub fn get(&self, index: usize) -> Option<&Task> {
        self.tasks.get(index)
    }

    pub fn len(&self) -> usize {
        self.tasks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }

    // --- Business logic: the iterator toolkit (Lesson 09) behind `pub` walls ---

    pub fn count_done(&self) -> usize {
        self.tasks.iter().filter(|t| t.is_done()).count()
    }

    pub fn count_by_priority(&self, priority: Priority) -> usize {
        self.tasks
            .iter()
            .filter(|t| t.priority() == priority)
            .count()
    }

    // Exercise 3: add `pub fn all(&self) -> &[Task]` here.
}

/// UNIT TESTS live WITH the code they test. `#[cfg(test)]` = "compile this
/// module only when running `cargo test`." `use super::*;` pulls in
/// everything from the parent module — note `super::` in action.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_tasks_by_priority() {
        let mut store = TaskStore::new();
        store.add(Task::new("urgent", Priority::High));
        store.add(Task::new("later", Priority::Low));
        store.add(Task::new("eventually", Priority::Low));

        assert_eq!(store.len(), 3);
        assert_eq!(store.count_by_priority(Priority::High), 1);
        assert_eq!(store.count_by_priority(Priority::Low), 2);
    }

    #[test]
    fn completing_validates_index() {
        let mut store = TaskStore::new();
        store.add(Task::new("only one", Priority::Medium));

        assert!(store.complete(0));
        assert!(!store.complete(99)); // out of bounds -> false, no panic
    }
}
