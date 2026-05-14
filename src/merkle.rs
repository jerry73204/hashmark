use serde::{Deserialize, Serialize};
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
};

pub type Digest = u64;

/// A node in the Merkle tree with its computed hash.
///
/// This type is serializable, allowing Merkle trees to be transmitted
/// alongside data for efficient change detection on remote peers.
///
/// # Example
///
/// ```
/// use hashmark::{tree_hash, Merkle};
/// use serde_json;
///
/// #[derive(serde::Serialize)]
/// struct Data {
///     value: u32,
/// }
///
/// let data = Data { value: 42 };
/// let merkle = tree_hash(&data).unwrap();
///
/// // Serialize the Merkle tree
/// let json = serde_json::to_string(&merkle).unwrap();
///
/// // Deserialize on the receiving end
/// let received: Merkle = serde_json::from_str(&json).unwrap();
/// assert_eq!(merkle.digest, received.digest);
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Merkle {
    pub digest: Digest,
    pub node: Node,
}

/// The type of node in the Merkle tree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Node {
    /// Leaf node (primitives, strings, bytes)
    Leaf(LeafType),
    /// Struct with named fields
    Struct(StructNode),
    /// Sequence (arrays, vecs)
    Seq(SeqNode),
    /// Enum variant
    Enum(EnumNode),
    /// Map (HashMap, BTreeMap)
    Map(MapNode),
    /// Unit type
    Unit,
    /// None/null
    None,
}

/// The type of a leaf node (primitives).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LeafType {
    Bool,
    I8,
    I16,
    I32,
    I64,
    I128,
    U8,
    U16,
    U32,
    U64,
    U128,
    F32,
    F64,
    Char,
    Str,
    Bytes,
}

/// A struct node containing named fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StructNode {
    pub name: String,
    pub fields: Vec<(String, Merkle)>,
}

/// A sequence node containing ordered elements.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SeqNode {
    pub elements: Vec<Merkle>,
}

/// An enum node containing variant information.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnumNode {
    pub name: String,
    pub variant: String,
    pub variant_index: u32,
    pub data: Option<Box<Merkle>>,
}

/// A map node containing key-value pairs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapNode {
    pub entries: Vec<(String, Merkle)>,
}

impl Merkle {
    pub fn leaf<T: Hash>(value: T, leaf_type: LeafType) -> Self {
        let mut hasher = DefaultHasher::new();
        value.hash(&mut hasher);
        Self {
            digest: hasher.finish(),
            node: Node::Leaf(leaf_type),
        }
    }

    pub fn unit() -> Self {
        Self {
            digest: 0,
            node: Node::Unit,
        }
    }

    pub fn none() -> Self {
        Self {
            digest: 0,
            node: Node::None,
        }
    }

    pub fn struct_node(name: impl Into<String>, fields: Vec<(String, Merkle)>) -> Self {
        let mut hasher = DefaultHasher::new();

        // Hash struct name
        let name = name.into();
        name.hash(&mut hasher);

        // Hash all field digests
        for (field_name, merkle) in &fields {
            field_name.hash(&mut hasher);
            hasher.write_u64(merkle.digest);
        }

        Self {
            digest: hasher.finish(),
            node: Node::Struct(StructNode { name, fields }),
        }
    }

    pub fn seq_node(elements: Vec<Merkle>) -> Self {
        let mut hasher = DefaultHasher::new();

        // Hash length
        hasher.write_usize(elements.len());

        // Hash all element digests
        for merkle in &elements {
            hasher.write_u64(merkle.digest);
        }

        Self {
            digest: hasher.finish(),
            node: Node::Seq(SeqNode { elements }),
        }
    }

    pub fn enum_node(
        name: impl Into<String>,
        variant: impl Into<String>,
        variant_index: u32,
        data: Option<Merkle>,
    ) -> Self {
        let mut hasher = DefaultHasher::new();

        let name = name.into();
        let variant = variant.into();

        name.hash(&mut hasher);
        variant.hash(&mut hasher);
        hasher.write_u32(variant_index);

        if let Some(ref d) = data {
            hasher.write_u64(d.digest);
        }

        Self {
            digest: hasher.finish(),
            node: Node::Enum(EnumNode {
                name,
                variant,
                variant_index,
                data: data.map(Box::new),
            }),
        }
    }

    pub fn map_node(mut entries: Vec<(String, Merkle)>) -> Self {
        // Sort entries by key for consistent hashing
        entries.sort_by(|a, b| a.0.cmp(&b.0));

        let mut hasher = DefaultHasher::new();

        for (key, merkle) in &entries {
            key.hash(&mut hasher);
            hasher.write_u64(merkle.digest);
        }

        Self {
            digest: hasher.finish(),
            node: Node::Map(MapNode { entries }),
        }
    }

    /// Verify that this Merkle tree matches the given data.
    ///
    /// Returns `true` if the data produces the same Merkle tree (same root digest),
    /// `false` otherwise.
    ///
    /// # Example
    ///
    /// ```
    /// use hashmark::tree_hash;
    /// use serde::Serialize;
    ///
    /// #[derive(Serialize)]
    /// struct Data {
    ///     value: u32,
    /// }
    ///
    /// let data = Data { value: 42 };
    /// let merkle = tree_hash(&data).unwrap();
    ///
    /// // Verify the merkle tree matches the data
    /// assert!(merkle.verify(&data).unwrap());
    ///
    /// // Different data won't match
    /// let other = Data { value: 99 };
    /// assert!(!merkle.verify(&other).unwrap());
    /// ```
    pub fn verify<T: serde::Serialize>(
        &self,
        data: &T,
    ) -> Result<bool, crate::error::TreeHashError> {
        let computed = crate::serializer::tree_hash(data)?;
        Ok(self.digest == computed.digest)
    }

    /// Compare this Merkle tree with another and return the differences.
    ///
    /// This is a convenience method that calls [`merkle_diff`](crate::merkle_diff).
    ///
    /// # Example
    ///
    /// ```
    /// use hashmark::{tree_hash, Diff};
    /// use serde::Serialize;
    ///
    /// #[derive(Serialize)]
    /// struct Data {
    ///     value: u32,
    /// }
    ///
    /// let m1 = tree_hash(&Data { value: 1 }).unwrap();
    /// let m2 = tree_hash(&Data { value: 2 }).unwrap();
    ///
    /// match m1.diff(&m2) {
    ///     Diff::Same => println!("No changes"),
    ///     Diff::Different(detail) => {
    ///         for (path, change) in detail.changed_paths() {
    ///             println!("{}: {:?}", path, change);
    ///         }
    ///     }
    /// }
    /// ```
    pub fn diff(&self, other: &Merkle) -> crate::diff::Diff {
        crate::diff::merkle_diff(self, other)
    }

    /// Compare local data against this Merkle tree.
    ///
    /// This is useful when you receive a Merkle tree from a remote peer
    /// and want to find what changed compared to your local data.
    ///
    /// # Example
    ///
    /// ```
    /// use hashmark::{tree_hash, Diff};
    /// use serde::Serialize;
    ///
    /// #[derive(Serialize)]
    /// struct Config {
    ///     port: u16,
    ///     host: String,
    /// }
    ///
    /// // Remote peer sends their Merkle tree
    /// let remote_config = Config {
    ///     port: 8080,
    ///     host: "remote.com".into(),
    /// };
    /// let remote_merkle = tree_hash(&remote_config).unwrap();
    ///
    /// // Compare against local data
    /// let local_config = Config {
    ///     port: 9000,
    ///     host: "remote.com".into(),
    /// };
    /// let diff = remote_merkle.diff_with_data(&local_config).unwrap();
    ///
    /// match diff {
    ///     Diff::Same => println!("In sync!"),
    ///     Diff::Different(detail) => {
    ///         for (path, _) in detail.changed_paths() {
    ///             println!("Changed: {}", path);
    ///         }
    ///     }
    /// }
    /// ```
    pub fn diff_with_data<T: serde::Serialize>(
        &self,
        data: &T,
    ) -> Result<crate::diff::Diff, crate::error::TreeHashError> {
        let data_merkle = crate::serializer::tree_hash(data)?;
        Ok(crate::diff::merkle_diff(self, &data_merkle))
    }

    /// Compare local data against this Merkle tree and get references to local fields.
    ///
    /// This is useful when you receive a Merkle tree from a remote peer and want to:
    /// 1. Find what changed compared to your local data
    /// 2. Access the actual local field values for those changes
    ///
    /// Unlike [`diff_reflect`](crate::diff_reflect), this only provides references to
    /// local fields since the remote data is not available (only its Merkle tree).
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
    ///     debug: bool,
    /// }
    ///
    /// // Simulate receiving a Merkle tree from remote peer
    /// let remote = Config {
    ///     port: 8080,
    ///     debug: false,
    /// };
    /// let remote_merkle = tree_hash(&remote).unwrap();
    /// // In practice: let remote_merkle: Merkle = serde_json::from_str(&received)?;
    ///
    /// // Compare against local data
    /// let local = Config {
    ///     port: 9000,
    ///     debug: false,
    /// };
    /// let changes = remote_merkle.diff_with_data_reflect(&local).unwrap();
    ///
    /// for change in &changes {
    ///     println!("Changed: {}", change.path);
    ///     if let Some(val) = &change.local {
    ///         if let Some(port) = val.try_downcast_ref::<u16>() {
    ///             println!("  Local port: {}", port);
    ///         }
    ///     }
    /// }
    /// ```
    pub fn diff_with_data_reflect<'a, T>(
        &self,
        local: &'a T,
    ) -> Result<Vec<crate::reflect::LocalChange<'a>>, crate::error::TreeHashError>
    where
        T: serde::Serialize + bevy_reflect::Reflect,
    {
        use crate::{
            diff::{merkle_diff, ChangeType, Diff},
            reflect::LocalChange,
        };
        use bevy_reflect::GetPath;

        // Build merkle tree from local data
        let local_merkle = crate::serializer::tree_hash(local)?;

        // Compare: self (remote) vs local_merkle
        match merkle_diff(self, &local_merkle) {
            Diff::Same => Ok(vec![]),
            Diff::Different(detail) => {
                let mut changes = Vec::new();

                for (path, change_type) in detail.changed_paths() {
                    let reflect_path = path.to_reflect_path();

                    // Get reference to local field
                    // For "Removed" (exists in remote, not local), local will be None
                    let local_ref = if !matches!(change_type, ChangeType::Removed) {
                        local.reflect_path(reflect_path.as_str()).ok()
                    } else {
                        None
                    };

                    changes.push(LocalChange {
                        path,
                        change_type,
                        local: local_ref,
                    });
                }

                Ok(changes)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{diff::Diff, serializer::tree_hash};

    #[derive(serde::Serialize, serde::Deserialize)]
    struct TestData {
        name: String,
        value: u32,
    }

    #[test]
    fn test_merkle_serialization_roundtrip() {
        let data = TestData {
            name: "test".into(),
            value: 42,
        };
        let merkle = tree_hash(&data).unwrap();

        // Serialize to JSON
        let json = serde_json::to_string(&merkle).unwrap();

        // Deserialize back
        let deserialized: Merkle = serde_json::from_str(&json).unwrap();

        // Should be identical
        assert_eq!(merkle.digest, deserialized.digest);
        assert_eq!(merkle.node, deserialized.node);
    }

    #[test]
    fn test_merkle_verify_matching_data() {
        let data = TestData {
            name: "hello".into(),
            value: 123,
        };
        let merkle = tree_hash(&data).unwrap();

        assert!(merkle.verify(&data).unwrap());
    }

    #[test]
    fn test_merkle_verify_different_data() {
        let data1 = TestData {
            name: "hello".into(),
            value: 123,
        };
        let data2 = TestData {
            name: "world".into(),
            value: 456,
        };
        let merkle = tree_hash(&data1).unwrap();

        assert!(!merkle.verify(&data2).unwrap());
    }

    #[test]
    fn test_merkle_diff_same() {
        let data = TestData {
            name: "test".into(),
            value: 42,
        };
        let m1 = tree_hash(&data).unwrap();
        let m2 = tree_hash(&data).unwrap();

        assert_eq!(m1.diff(&m2), Diff::Same);
    }

    #[test]
    fn test_merkle_diff_different() {
        let data1 = TestData {
            name: "test".into(),
            value: 1,
        };
        let data2 = TestData {
            name: "test".into(),
            value: 2,
        };
        let m1 = tree_hash(&data1).unwrap();
        let m2 = tree_hash(&data2).unwrap();

        assert!(matches!(m1.diff(&m2), Diff::Different(_)));
    }

    #[test]
    fn test_merkle_diff_with_data() {
        let remote_data = TestData {
            name: "remote".into(),
            value: 100,
        };
        let local_data = TestData {
            name: "local".into(),
            value: 100,
        };

        let remote_merkle = tree_hash(&remote_data).unwrap();
        let diff = remote_merkle.diff_with_data(&local_data).unwrap();

        // Name is different, so should have changes
        assert!(matches!(diff, Diff::Different(_)));
    }

    #[test]
    fn test_merkle_diff_with_data_same() {
        let data = TestData {
            name: "same".into(),
            value: 42,
        };

        let merkle = tree_hash(&data).unwrap();
        let diff = merkle.diff_with_data(&data).unwrap();

        assert_eq!(diff, Diff::Same);
    }

    #[test]
    fn test_deserialized_merkle_can_diff() {
        let data1 = TestData {
            name: "first".into(),
            value: 1,
        };
        let data2 = TestData {
            name: "second".into(),
            value: 2,
        };

        // Simulate sending merkle over network
        let m1 = tree_hash(&data1).unwrap();
        let json = serde_json::to_string(&m1).unwrap();
        let received: Merkle = serde_json::from_str(&json).unwrap();

        // Should be able to diff with local data
        let m2 = tree_hash(&data2).unwrap();
        let diff = received.diff(&m2);

        assert!(matches!(diff, Diff::Different(_)));
    }

    // Tests for diff_with_data_reflect
    #[derive(serde::Serialize, bevy_reflect::Reflect)]
    struct ReflectData {
        name: String,
        count: u32,
    }

    #[test]
    fn test_diff_with_data_reflect_basic() {
        let remote = ReflectData {
            name: "remote".into(),
            count: 10,
        };
        let local = ReflectData {
            name: "local".into(),
            count: 10,
        };

        let remote_merkle = tree_hash(&remote).unwrap();
        let changes = remote_merkle.diff_with_data_reflect(&local).unwrap();

        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].path.to_string(), "name");

        // Should have reference to local value
        let local_val = changes[0].local.unwrap();
        assert_eq!(local_val.try_downcast_ref::<String>().unwrap(), "local");
    }

    #[test]
    fn test_diff_with_data_reflect_no_changes() {
        let data = ReflectData {
            name: "same".into(),
            count: 42,
        };

        let merkle = tree_hash(&data).unwrap();
        let changes = merkle.diff_with_data_reflect(&data).unwrap();

        assert!(changes.is_empty());
    }

    #[test]
    fn test_diff_with_data_reflect_multiple_changes() {
        let remote = ReflectData {
            name: "remote".into(),
            count: 100,
        };
        let local = ReflectData {
            name: "local".into(),
            count: 200,
        };

        let remote_merkle = tree_hash(&remote).unwrap();
        let changes = remote_merkle.diff_with_data_reflect(&local).unwrap();

        assert_eq!(changes.len(), 2);

        // Check we can access both local values
        for change in &changes {
            assert!(change.local.is_some());
        }
    }

    #[test]
    fn test_diff_with_data_reflect_from_deserialized() {
        let remote = ReflectData {
            name: "remote".into(),
            count: 50,
        };
        let local = ReflectData {
            name: "local".into(),
            count: 50,
        };

        // Simulate receiving merkle over network
        let remote_merkle = tree_hash(&remote).unwrap();
        let json = serde_json::to_string(&remote_merkle).unwrap();
        let received: Merkle = serde_json::from_str(&json).unwrap();

        // Should work with deserialized merkle
        let changes = received.diff_with_data_reflect(&local).unwrap();

        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].path.to_string(), "name");
    }
}
