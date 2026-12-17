use modules_and_crates::{Priority, Task, TaskStore, report};

#[test]
fn integration_workflow_tracks_completion_and_reports() {
    let mut store = TaskStore::new();
    store.add(Task::new("write unit tests", Priority::High));
    store.add(Task::new("add integration suite", Priority::Medium));
    store.add(Task::new("polish docs", Priority::Low));

    assert_eq!(store.len(), 3);
    assert_eq!(store.count_done(), 0);
    assert!(store.complete(1));
    assert!(!store.complete(42));
    assert_eq!(store.count_done(), 1);

    let summary = report::summary(&store);
    assert!(summary.contains("3 task(s), 1 done"));
    let breakdown = report::by_priority(&store);
    assert_eq!(breakdown, "high: 1, medium: 1, low: 1");
}
