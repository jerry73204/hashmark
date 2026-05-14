//! Runtime field reference access using bevy_reflect.
//!
//! This module provides the ability to get actual references to changed fields,
//! not just their paths. It combines serde-based tree hashing with bevy_reflect's
//! runtime reflection capabilities.
//!
//! # Example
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
//! }
//! ```

use bevy_reflect::{GetPath, PartialReflect, Reflect};
use serde::Serialize;

use crate::{
    diff::{merkle_diff, ChangeType, Diff},
    error::TreeHashError,
    path::FieldPath,
    serializer::tree_hash,
};

/// A detected change with references to the actual field values.
///
/// This struct is returned by [`diff_reflect`] and contains:
/// - The path to the changed field
/// - The type of change (Modified, Added, Removed, etc.)
/// - Optional references to the old and new values
///
/// # Accessing Values
///
/// The `old` and `new` fields are `Option<&dyn PartialReflect>`. You can:
/// - Check if they're `Some` or `None` (e.g., `None` for `old` if the field was added)
/// - Downcast to concrete types using `try_downcast_ref::<T>()`
///
/// # Example
///
/// ```
/// use bevy_reflect::Reflect;
/// use hashmark::diff_reflect;
/// use serde::Serialize;
///
/// #[derive(Serialize, Reflect)]
/// struct Data {
///     value: u32,
/// }
///
/// let old = Data { value: 1 };
/// let new = Data { value: 2 };
///
/// let changes = diff_reflect(&old, &new).unwrap();
/// if let Some(change) = changes.first() {
///     if let Some(old_val) = &change.old {
///         if let Some(n) = old_val.try_downcast_ref::<u32>() {
///             println!("Old value: {}", n);
///         }
///     }
/// }
/// ```
#[derive(Debug)]
pub struct ReflectedChange<'a> {
    /// The path to the changed field (e.g., "address.city").
    pub path: FieldPath,

    /// The type of change detected.
    pub change_type: ChangeType,

    /// Reference to the old value, if available.
    ///
    /// This will be `None` for:
    /// - Added fields/elements
    /// - Fields that couldn't be resolved via reflection
    pub old: Option<&'a dyn PartialReflect>,

    /// Reference to the new value, if available.
    ///
    /// This will be `None` for:
    /// - Removed fields/elements
    /// - Fields that couldn't be resolved via reflection
    pub new: Option<&'a dyn PartialReflect>,
}

/// A change detected when comparing local data against a remote Merkle tree.
///
/// Unlike [`ReflectedChange`], this only contains a reference to the local field
/// since the remote data is not available (only its Merkle tree).
///
/// # Example
///
/// ```
/// use bevy_reflect::Reflect;
/// use hashmark::{tree_hash, ChangeType};
/// use serde::Serialize;
///
/// #[derive(Serialize, Reflect)]
/// struct Config {
///     port: u16,
///     host: String,
/// }
///
/// // Remote peer sends their Merkle tree (not the actual data)
/// let remote_config = Config {
///     port: 8080,
///     host: "server.com".into(),
/// };
/// let remote_merkle = tree_hash(&remote_config).unwrap();
///
/// // Compare against local data and get references
/// let local_config = Config {
///     port: 9000,
///     host: "server.com".into(),
/// };
/// let changes = remote_merkle.diff_with_data_reflect(&local_config).unwrap();
///
/// for change in &changes {
///     println!("Changed: {} ({:?})", change.path, change.change_type);
///     if let Some(local_val) = &change.local {
///         if let Some(port) = local_val.try_downcast_ref::<u16>() {
///             println!("  Local value: {}", port);
///         }
///     }
/// }
/// ```
#[derive(Debug)]
pub struct LocalChange<'a> {
    /// The path to the changed field (e.g., "address.city").
    pub path: FieldPath,

    /// The type of change detected.
    pub change_type: ChangeType,

    /// Reference to the local field value, if available.
    ///
    /// This will be `None` for:
    /// - Fields that exist in remote but not locally (Added from remote's perspective)
    /// - Fields that couldn't be resolved via reflection
    pub local: Option<&'a dyn PartialReflect>,
}

/// Diff two values and return references to changed fields.
///
/// This function combines three operations:
/// 1. Builds Merkle trees from both values using serde serialization
/// 2. Computes the diff to find changed paths
/// 3. Uses bevy_reflect to get references to the actual changed fields
///
/// # Type Requirements
///
/// The type `T` must implement both:
/// - `Serialize` - for building the Merkle tree
/// - `Reflect` - for accessing field references
///
/// # Return Value
///
/// Returns a `Vec<ReflectedChange>` where each element represents a detected change.
/// If the values are identical, returns an empty `Vec`.
///
/// # Errors
///
/// Returns `TreeHashError` if:
/// - Serialization fails
/// - (Path resolution failures are handled gracefully by returning `None` for references)
///
/// # Example
///
/// ```
/// use bevy_reflect::Reflect;
/// use hashmark::{diff_reflect, ChangeType};
/// use serde::Serialize;
///
/// #[derive(Serialize, Reflect)]
/// struct Config {
///     port: u16,
///     host: String,
/// }
///
/// let old = Config {
///     port: 8080,
///     host: "localhost".into(),
/// };
/// let new = Config {
///     port: 9000,
///     host: "localhost".into(),
/// };
///
/// let changes = diff_reflect(&old, &new).unwrap();
///
/// assert_eq!(changes.len(), 1);
/// assert_eq!(changes[0].path.to_string(), "port");
/// assert_eq!(changes[0].change_type, ChangeType::Modified);
/// ```
pub fn diff_reflect<'a, T>(
    old: &'a T,
    new: &'a T,
) -> Result<Vec<ReflectedChange<'a>>, TreeHashError>
where
    T: Serialize + Reflect,
{
    // Build merkle trees
    let m_old = tree_hash(old)?;
    let m_new = tree_hash(new)?;

    // Find changes
    match merkle_diff(&m_old, &m_new) {
        Diff::Same => Ok(vec![]),
        Diff::Different(detail) => {
            let mut changes = Vec::new();

            // For each changed path, get references
            for (path, change_type) in detail.changed_paths() {
                let reflect_path = path.to_reflect_path();

                // Try to get references - these may fail for some paths
                // (e.g., enum variants, map keys), so we handle failures gracefully
                let old_ref = if !matches!(change_type, ChangeType::Added) {
                    old.reflect_path(reflect_path.as_str()).ok()
                } else {
                    None
                };

                let new_ref = if !matches!(change_type, ChangeType::Removed) {
                    new.reflect_path(reflect_path.as_str()).ok()
                } else {
                    None
                };

                changes.push(ReflectedChange {
                    path,
                    change_type,
                    old: old_ref,
                    new: new_ref,
                });
            }

            Ok(changes)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Serialize, Reflect)]
    struct SimpleData {
        value: u32,
    }

    #[derive(Serialize, Reflect)]
    struct User {
        name: String,
        age: u32,
    }

    #[derive(Serialize, Reflect)]
    struct Address {
        city: String,
        zip: String,
    }

    #[derive(Serialize, Reflect)]
    struct Person {
        name: String,
        address: Address,
    }

    #[derive(Serialize, Reflect)]
    struct Container {
        items: Vec<u32>,
    }

    #[test]
    fn test_diff_reflect_basic() {
        let old = SimpleData { value: 1 };
        let new = SimpleData { value: 2 };

        let changes = diff_reflect(&old, &new).unwrap();

        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].path.to_string(), "value");
        assert_eq!(changes[0].change_type, ChangeType::Modified);

        // Verify we can access the actual values
        let old_val = changes[0].old.unwrap();
        let new_val = changes[0].new.unwrap();

        assert_eq!(*old_val.try_downcast_ref::<u32>().unwrap(), 1);
        assert_eq!(*new_val.try_downcast_ref::<u32>().unwrap(), 2);
    }

    #[test]
    fn test_diff_reflect_no_changes() {
        let old = SimpleData { value: 42 };
        let new = SimpleData { value: 42 };

        let changes = diff_reflect(&old, &new).unwrap();

        assert!(changes.is_empty());
    }

    #[test]
    fn test_diff_reflect_nested() {
        let old = Person {
            name: "Alice".into(),
            address: Address {
                city: "NYC".into(),
                zip: "10001".into(),
            },
        };
        let new = Person {
            name: "Alice".into(),
            address: Address {
                city: "LA".into(),
                zip: "10001".into(),
            },
        };

        let changes = diff_reflect(&old, &new).unwrap();

        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].path.to_string(), "address.city");
        assert_eq!(changes[0].change_type, ChangeType::Modified);

        // Verify we can access nested values
        let old_city = changes[0].old.unwrap();
        let new_city = changes[0].new.unwrap();

        assert_eq!(old_city.try_downcast_ref::<String>().unwrap(), "NYC");
        assert_eq!(new_city.try_downcast_ref::<String>().unwrap(), "LA");
    }

    #[test]
    fn test_diff_reflect_multiple_changes() {
        let old = User {
            name: "Alice".into(),
            age: 30,
        };
        let new = User {
            name: "Bob".into(),
            age: 31,
        };

        let changes = diff_reflect(&old, &new).unwrap();

        assert_eq!(changes.len(), 2);

        // Check that both fields are detected
        let paths: Vec<_> = changes.iter().map(|c| c.path.to_string()).collect();
        assert!(paths.contains(&"name".to_string()));
        assert!(paths.contains(&"age".to_string()));
    }

    #[test]
    fn test_diff_reflect_downcast() {
        let old = User {
            name: "Alice".into(),
            age: 30,
        };
        let new = User {
            name: "Alice".into(),
            age: 31,
        };

        let changes = diff_reflect(&old, &new).unwrap();

        assert_eq!(changes.len(), 1);

        let change = &changes[0];
        let old_age = change.old.unwrap().try_downcast_ref::<u32>().unwrap();
        let new_age = change.new.unwrap().try_downcast_ref::<u32>().unwrap();

        assert_eq!(*old_age, 30);
        assert_eq!(*new_age, 31);
    }

    #[test]
    fn test_diff_reflect_vec_modification() {
        let old = Container {
            items: vec![1, 2, 3],
        };
        let new = Container {
            items: vec![1, 5, 3],
        };

        let changes = diff_reflect(&old, &new).unwrap();

        // Should detect the modified element at index 1
        assert!(!changes.is_empty());
        let modified_change = changes
            .iter()
            .find(|c| c.change_type == ChangeType::Modified);
        assert!(modified_change.is_some());
    }

    #[test]
    fn test_diff_reflect_vec_added() {
        let old = Container { items: vec![1, 2] };
        let new = Container {
            items: vec![1, 2, 3],
        };

        let changes = diff_reflect(&old, &new).unwrap();

        // Should detect the added element
        let added_change = changes.iter().find(|c| c.change_type == ChangeType::Added);
        assert!(added_change.is_some());
        assert_eq!(added_change.unwrap().path.to_string(), "items[2]");
    }

    #[test]
    fn test_diff_reflect_vec_removed() {
        let old = Container {
            items: vec![1, 2, 3],
        };
        let new = Container { items: vec![1, 2] };

        let changes = diff_reflect(&old, &new).unwrap();

        // Should detect the removed element
        let removed_change = changes
            .iter()
            .find(|c| c.change_type == ChangeType::Removed);
        assert!(removed_change.is_some());
        assert_eq!(removed_change.unwrap().path.to_string(), "items[2]");
    }
}
