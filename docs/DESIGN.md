# Serde-based Tree Hash Design

## Overview

Instead of a custom `TreeHash` derive macro, we can build the Merkle tree by implementing a custom serde `Serializer`. This leverages serde's existing traversal infrastructure.

## Architecture

```
┌─────────────────┐     ┌──────────────────────┐     ┌─────────────┐
│ #[derive(       │     │  TreeHashSerializer  │     │   Merkel    │
│   Serialize     │ ──► │  (impl Serializer)   │ ──► │   Tree      │
│ )]              │     │                      │     │             │
└─────────────────┘     └──────────────────────┘     └─────────────┘
```

## Key Components

### 1. TreeHashSerializer

A custom `serde::Serializer` that builds a Merkle tree instead of producing bytes.

```rust
use serde::{ser, Serialize};

pub struct TreeHashSerializer<H: BuildHasher> {
    hasher: H,
}

impl<H: BuildHasher> ser::Serializer for TreeHashSerializer<H> {
    type Ok = Merkel;
    type Error = TreeHashError;

    // For structs - track field names
    type SerializeStruct = StructSerializer<H>;
    type SerializeSeq = SeqSerializer<H>;
    // ... etc

    fn serialize_bool(self, v: bool) -> Result<Merkel, Self::Error> {
        Ok(Merkel {
            digest: self.hasher.hash_one(v),
            node: Node::Leaf(LeafType::Bool),
        })
    }

    fn serialize_struct(
        self,
        name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error> {
        Ok(StructSerializer {
            hasher: self.hasher,
            name: name.to_string(),
            fields: Vec::with_capacity(len),
        })
    }

    // ... implement all serialize_* methods
}
```

### 2. Field Path Tracking

Track the path to each field for better diff output:

```rust
#[derive(Debug, Clone)]
pub struct FieldPath {
    segments: Vec<PathSegment>,
}

#[derive(Debug, Clone)]
pub enum PathSegment {
    Field(String),      // Struct field: "name"
    Index(usize),       // Array/Vec index: [0]
    Variant(String),    // Enum variant: "Some"
    MapKey(String),     // Map key: {"key"}
}

impl Display for FieldPath {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // Output: "user.addresses[0].city"
        for (i, seg) in self.segments.iter().enumerate() {
            match seg {
                PathSegment::Field(name) => {
                    if i > 0 { write!(f, ".")?; }
                    write!(f, "{}", name)?;
                }
                PathSegment::Index(idx) => write!(f, "[{}]", idx)?,
                PathSegment::Variant(name) => {
                    if i > 0 { write!(f, ".")?; }
                    write!(f, "{}", name)?;
                }
                PathSegment::MapKey(key) => write!(f, "{{{}}}", key)?,
            }
        }
        Ok(())
    }
}
```

### 3. Enhanced Merkel Node

Store field names in the tree for diff reporting:

```rust
#[derive(Debug, Clone)]
pub struct Merkel {
    pub digest: Digest,
    pub node: Node,
}

#[derive(Debug, Clone)]
pub enum Node {
    Leaf(LeafType),
    Struct(StructNode),
    Seq(SeqNode),
    Enum(EnumNode),
    Map(MapNode),
}

#[derive(Debug, Clone)]
pub struct StructNode {
    pub name: String,
    pub fields: Vec<(String, Merkel)>,  // (field_name, merkle)
}

#[derive(Debug, Clone)]
pub struct EnumNode {
    pub name: String,
    pub variant: String,
    pub data: Option<Box<Merkel>>,
}
```

### 4. Enhanced Diff Output

With field names, diffs become much more readable:

```rust
#[derive(Debug, Clone)]
pub enum DiffDetail {
    Value,
    Struct {
        changed_fields: Vec<(String, Diff)>,  // ("name", diff)
    },
    Seq {
        added: Vec<usize>,
        removed: Vec<usize>,
        modified: Vec<(usize, Diff)>,
    },
    Enum {
        old_variant: String,
        new_variant: String,
        inner: Option<Box<Diff>>,
    },
    Map {
        added_keys: Vec<String>,
        removed_keys: Vec<String>,
        modified: Vec<(String, Diff)>,
    },
}

// Pretty printing
impl Diff {
    pub fn paths(&self) -> Vec<(FieldPath, ChangeType)> {
        // Returns: [
        //   ("user.name", Changed),
        //   ("user.addresses[0].city", Changed),
        //   ("user.tags[2]", Added),
        // ]
    }
}
```

## Usage Example

```rust
use serde::Serialize;
use hash_diff_serde::{tree_hash, diff, Diff};

#[derive(Serialize)]
struct User {
    id: u64,
    name: String,
    address: Address,
    tags: Vec<String>,
}

#[derive(Serialize)]
struct Address {
    city: String,
    zip: String,
}

fn main() {
    let user1 = User {
        id: 1,
        name: "Alice".into(),
        address: Address { city: "NYC".into(), zip: "10001".into() },
        tags: vec!["admin".into()],
    };

    let user2 = User {
        id: 1,
        name: "Alice".into(),
        address: Address { city: "LA".into(), zip: "90001".into() },
        tags: vec!["admin".into(), "active".into()],
    };

    let m1 = tree_hash(&user1)?;
    let m2 = tree_hash(&user2)?;

    let diff = diff(&m1, &m2);

    // Pretty output:
    // Changed: address.city ("NYC" -> "LA")
    // Changed: address.zip ("10001" -> "90001")
    // Added: tags[1] ("active")

    for (path, change) in diff.paths() {
        println!("{}: {:?}", path, change);
    }
}
```

## Implementation Plan

### Phase 1: Core Serializer
- [ ] Implement `TreeHashSerializer` with all `serialize_*` methods
- [ ] Handle primitives, strings, bytes
- [ ] Implement `SerializeStruct` for structs
- [ ] Implement `SerializeSeq` for sequences

### Phase 2: Complex Types
- [ ] Implement `SerializeMap` for maps
- [ ] Implement `SerializeTupleVariant`, `SerializeStructVariant` for enums
- [ ] Handle newtype wrappers
- [ ] Handle `Option<T>`

### Phase 3: Field Path Tracking
- [ ] Add `FieldPath` type
- [ ] Track paths during serialization
- [ ] Store paths in Merkel nodes

### Phase 4: Enhanced Diff
- [ ] Update diff algorithm for named fields
- [ ] Implement `paths()` method for flattened output
- [ ] Add pretty-printing for diffs

### Phase 5: Serde Attribute Support
- [ ] Handle `#[serde(skip)]`
- [ ] Handle `#[serde(rename = "...")]`
- [ ] Handle `#[serde(flatten)]`
- [ ] Handle `#[serde(with = "...")]`

## Comparison: Custom Derive vs Serde

| Feature | Custom Derive | Serde-based |
|---------|--------------|-------------|
| Setup | `#[derive(TreeHash)]` | `#[derive(Serialize)]` |
| Field names in diff | No (indices only) | Yes |
| Existing ecosystem | New | Leverages serde |
| Custom types | Implement trait | Implement Serialize |
| Skip fields | Custom attribute | `#[serde(skip)]` |
| Rename fields | Custom attribute | `#[serde(rename)]` |
| Flatten | Not supported | `#[serde(flatten)]` |
| Performance | Direct | Small overhead |

## Potential Challenges

1. **Serde Data Model Limitations**: Serde's data model is designed for serialization, not hashing. Some edge cases may need special handling.

2. **Hash Stability**: Need to ensure consistent ordering for maps (serde doesn't guarantee order).

3. **Recursive Types**: Need to handle `Box<Self>` and similar patterns.

4. **Performance**: One extra layer of abstraction compared to direct implementation.

## Alternative: Hybrid Approach

Keep both implementations:
- `hash-diff` - Current lightweight derive macro
- `hash-diff-serde` - Serde-based with field names

Users can choose based on their needs.
