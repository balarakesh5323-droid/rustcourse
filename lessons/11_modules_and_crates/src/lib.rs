//! lib.rs — the LIBRARY CRATE ROOT: the crate's public face.
//!
//! This package has BOTH src/lib.rs AND src/main.rs — a "lib + bin"
//! package, the canonical shape of real Rust projects:
//!
//!   - the LIBRARY (this file + modules) holds reusable, testable logic;
//!   - the BINARIES (main.rs, bin/*.rs) are thin entry points that
//!     `use` the library by package name.
//!
//! Two jobs happen in this file:
//!
//! 1. MODULE DECLARATIONS — `mod domain;` tells the compiler "the code
//!    in src/domain.rs is part of this crate." Rust never globs
//!    directories: a file the compiler isn't told about simply doesn't
//!    exist. (A module can also be a FOLDER with mod.rs — `report/mod.rs`
//!    — both styles work; pick one per project.)
//!
//! 2. RE-EXPORTS — `pub use` puts curated names at the crate root, so
//!    callers write `modules_and_crates::Task`, not
//!    `modules_and_crates::domain::Task`. The "front desk": internal
//!    file layout can be reshuffled without breaking anyone.
//!
//! Privacy summary: `mod domain;` (no `pub`) = the MODULE is private —
//! only the re-exported names escape. `pub mod report;` = the whole
//! module is a public namespace. Both are deliberate choices.

// 1. Module declarations — build the tree:
mod domain;
pub mod report;
mod store;

// 2. Re-exports — the crate's curated public API:
pub use crate::domain::{Priority, Task};
pub use crate::store::TaskStore;
