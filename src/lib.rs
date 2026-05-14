//! Serde-based Merkle tree hashing for efficient change detection.
//!
//! This crate provides tree hashing built on top of serde and bevy_reflect, enabling:
//! - Field name tracking for readable diffs
//! - Compatibility with any `Serialize` type
//! - Runtime field reference access via `Reflect`
//! - Support for all serde attributes
//!
//! # Basic Example (Path-based diff)
//!
//! ```
//! use hashmark::{merkle_diff, tree_hash, Diff};
//! use serde::Serialize;
//!
//! #[derive(Serialize)]
//! struct User {
//!     name: String,
//!     age: u32,
//! }
//!
//! let user1 = User {
//!     name: "Alice".into(),
//!     age: 30,
//! };
//! let user2 = User {
//!     name: "Alice".into(),
//!     age: 31,
//! };
//!
//! let m1 = tree_hash(&user1).unwrap();
//! let m2 = tree_hash(&user2).unwrap();
//!
//! match merkle_diff(&m1, &m2) {
//!     Diff::Same => println!("No changes"),
//!     Diff::Different(detail) => {
//!         for (path, _) in detail.changed_paths() {
//!             println!("Changed: {}", path);
//!         }
//!     }
//! }
//! ```
//!
//! # Advanced Example (With field references)
//!
//! ```
//! use bevy_reflect::Reflect;
//! use hashmark::{diff_reflect, ChangeType};
//! use serde::Serialize;
//!
//! #[derive(Serialize, Reflect)]
//! struct User {
//!     name: String,
//!     age: u32,
//! }
//!
//! let old = User {
//!     name: "Alice".into(),
//!     age: 30,
//! };
//! let new = User {
//!     name: "Alice".into(),
//!     age: 31,
//! };
//!
//! let changes = diff_reflect(&old, &new).unwrap();
//!
//! for change in &changes {
//!     println!("Changed: {} ({:?})", change.path, change.change_type);
//!
//!     // Access actual values via PartialReflect
//!     if let (Some(old_val), Some(new_val)) = (&change.old, &change.new) {
//!         if let (Some(old_n), Some(new_n)) = (
//!             old_val.try_downcast_ref::<u32>(),
//!             new_val.try_downcast_ref::<u32>(),
//!         ) {
//!             println!("  {} -> {}", old_n, new_n);
//!         }
//!     }
//! }
//! ```

mod diff;
mod error;
mod merkle;
mod path;
mod reflect;
mod serializer;

pub use diff::{merkle_diff, ChangeType, Diff, DiffDetail};
pub use error::TreeHashError;
pub use merkle::{Digest, EnumNode, LeafType, MapNode, Merkle, Node, SeqNode, StructNode};
pub use path::{FieldPath, PathSegment};
pub use reflect::{diff_reflect, LocalChange, ReflectedChange};
pub use serializer::tree_hash;

// Re-export bevy_reflect types for convenience
pub use bevy_reflect::PartialReflect;
