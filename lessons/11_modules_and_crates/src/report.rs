//! report.rs — the OUTERMOST layer: presentation.
//!
//! Report functions take domain data and RENDER it. They know about
//! Task/Priority (inner layer) and TaskStore (sibling), but the domain
//! knows nothing about reports — dependencies point inward only.
//!
//! This is the shape of most real "output" code: log lines, CLI tables,
//! email bodies, JSON responses — pure functions, data in, String out.

use crate::domain::{Priority, Task};
use crate::store::TaskStore;

/// Render ONE task: "[x] title (Priority)".
pub fn task_line(task: &Task) -> String {
    let mark = if task.is_done() { "x" } else { " " };
    format!("[{mark}] {} ({:?})", task.title(), task.priority())
}

/// Priority breakdown — business counts from the store, formatted here.
pub fn by_priority(store: &TaskStore) -> String {
    format!(
        "high: {}, medium: {}, low: {}",
        store.count_by_priority(Priority::High),
        store.count_by_priority(Priority::Medium),
        store.count_by_priority(Priority::Low)
    )
}

/// The headline: totals + breakdown in one line.
pub fn summary(store: &TaskStore) -> String {
    format!(
        "{} task(s), {} done — {}",
        store.len(),
        store.count_done(),
        by_priority(store)
    )
}
