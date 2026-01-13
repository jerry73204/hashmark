use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

pub type Digest = u64;

/// A node in the Merkle tree with its computed hash.
#[derive(Debug, Clone, PartialEq)]
pub struct Merkle {
    pub digest: Digest,
    pub node: Node,
}

/// The type of node in the Merkle tree.
#[derive(Debug, Clone, PartialEq)]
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

#[derive(Debug, Clone, PartialEq)]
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

#[derive(Debug, Clone, PartialEq)]
pub struct StructNode {
    pub name: String,
    pub fields: Vec<(String, Merkle)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SeqNode {
    pub elements: Vec<Merkle>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnumNode {
    pub name: String,
    pub variant: String,
    pub variant_index: u32,
    pub data: Option<Box<Merkle>>,
}

#[derive(Debug, Clone, PartialEq)]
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
}
