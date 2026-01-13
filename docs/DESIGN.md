# hash-diff Design

## Overview

hash-diff is a Rust library for efficient change detection using Merkle tree hashing, built on two foundations:

1. **Serde** - For tree construction and field name tracking via custom `Serializer`
2. **bevy_reflect** - For runtime field access and reference retrieval

This combination enables both identifying *what* changed (via serde-based diff) and accessing *references* to the changed fields (via bevy_reflect).

## Architecture

```
┌──────────────────────────────────────────────────────────────────────────┐
│                              User Types                                   │
│                  #[derive(Serialize, Reflect)]                           │
└──────────────────────────────────────────────────────────────────────────┘
                    │                              │
                    ▼                              ▼
┌──────────────────────────────┐    ┌──────────────────────────────────────┐
│     TreeHashSerializer       │    │         bevy_reflect                  │
│     (impl Serializer)        │    │         GetPath trait                 │
│                              │    │                                       │
│  • Builds Merkle tree        │    │  • Runtime field access               │
│  • Captures field names      │    │  • Path-based traversal               │
│  • Computes digests          │    │  • Type-erased references             │
└──────────────────────────────┘    └──────────────────────────────────────┘
                    │                              │
                    ▼                              │
┌──────────────────────────────┐                   │
│        merkle_diff()         │                   │
│                              │                   │
│  • Compares two trees        │                   │
│  • Returns changed paths     │                   │
│  • Early termination on      │                   │
│    matching digests          │                   │
└──────────────────────────────┘                   │
                    │                              │
                    ▼                              ▼
┌──────────────────────────────────────────────────────────────────────────┐
│                          diff_reflect()                                   │
│                                                                           │
│  • Combines merkle diff with reflect access                              │
│  • Returns ReflectedChange with actual field references                  │
│  • Enables: "what changed" + "get me the reference"                      │
└──────────────────────────────────────────────────────────────────────────┘
```

## Core Components

### 1. Merkle Tree via Serde Serializer

A custom `serde::Serializer` builds the Merkle tree instead of producing bytes:

```rust
pub fn tree_hash<T: Serialize>(value: &T) -> Result<Merkle, TreeHashError> {
    value.serialize(TreeHashSerializer::new())
}
```

The serializer captures:
- **Digests**: Hash values for change detection
- **Structure**: Node types (Struct, Seq, Enum, Map, Leaf)
- **Field names**: For human-readable diff output

### 2. Node Types

```rust
pub enum Node {
    Leaf(LeafType),           // Primitives, strings
    Struct(StructNode),       // Named fields: { name: "Alice", age: 30 }
    Seq(SeqNode),             // Ordered elements: [a, b, c]
    Enum(EnumNode),           // Variant + optional data
    Map(MapNode),             // Key-value pairs
    Unit,                     // ()
    None,                     // Option::None
}

pub struct StructNode {
    pub name: String,                    // Type name
    pub fields: Vec<(String, Merkle)>,   // (field_name, merkle)
}
```

### 3. Field Path System

Paths track the location of changes:

```rust
pub struct FieldPath {
    segments: Vec<PathSegment>,
}

pub enum PathSegment {
    Field(String),      // Struct field: "address"
    Index(usize),       // Array index: [0]
    Variant(String),    // Enum variant: "Some"
    MapKey(String),     // Map key: {"user_id"}
}

// Display: "user.address.city" or "items[2].name"
```

### 4. Path Conversion to bevy_reflect

Bridge between our path format and bevy_reflect's syntax:

```rust
impl FieldPath {
    /// Convert to bevy_reflect path string
    ///
    /// Examples:
    ///   Field("name")     -> ".name"
    ///   Index(0)          -> "[0]"
    ///   Variant("Some")   -> ".0"  (tuple variant access)
    ///   Field + Index     -> ".items[0]"
    pub fn to_reflect_path(&self) -> String;
}
```

### 5. Reflected Change Type

The result of diffing with field reference access:

```rust
/// A detected change with references to actual field values
pub struct ReflectedChange<'a> {
    /// Path to the changed field (e.g., "address.city")
    pub path: FieldPath,

    /// Type of change (Modified, Added, Removed, etc.)
    pub change_type: ChangeType,

    /// Reference to old value (None if Added)
    pub old: Option<&'a dyn PartialReflect>,

    /// Reference to new value (None if Removed)
    pub new: Option<&'a dyn PartialReflect>,
}
```

### 6. Main API: diff_reflect

```rust
use bevy_reflect::Reflect;
use serde::Serialize;

/// Diff two values and return references to changed fields
///
/// This combines:
/// 1. Serde serialization for tree building
/// 2. Merkle diff for change detection
/// 3. bevy_reflect for field reference access
pub fn diff_reflect<'a, T>(
    old: &'a T,
    new: &'a T,
) -> Result<Vec<ReflectedChange<'a>>, TreeHashError>
where
    T: Serialize + Reflect,
{
    // 1. Build merkle trees
    let m_old = tree_hash(old)?;
    let m_new = tree_hash(new)?;

    // 2. Find changes
    match merkle_diff(&m_old, &m_new) {
        Diff::Same => Ok(vec![]),
        Diff::Different(detail) => {
            let mut changes = Vec::new();

            // 3. For each changed path, get references
            for (path, change_type) in detail.changed_paths() {
                let reflect_path = path.to_reflect_path();

                let old_ref = old.reflect_path(&reflect_path).ok();
                let new_ref = new.reflect_path(&reflect_path).ok();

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
```

## Usage Example

```rust
use serde::Serialize;
use bevy_reflect::Reflect;
use hash_diff::{diff_reflect, ChangeType};

#[derive(Serialize, Reflect)]
struct User {
    name: String,
    email: String,
    address: Address,
}

#[derive(Serialize, Reflect)]
struct Address {
    city: String,
    zip: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let old = User {
        name: "Alice".into(),
        email: "alice@old.com".into(),
        address: Address { city: "NYC".into(), zip: "10001".into() },
    };

    let new = User {
        name: "Alice".into(),
        email: "alice@new.com".into(),
        address: Address { city: "LA".into(), zip: "90001".into() },
    };

    let changes = diff_reflect(&old, &new)?;

    for change in &changes {
        println!("Changed: {} ({:?})", change.path, change.change_type);

        // Access actual values via PartialReflect
        if let (Some(old_val), Some(new_val)) = (&change.old, &change.new) {
            // Downcast to concrete type
            if let (Some(old_str), Some(new_str)) = (
                old_val.try_downcast_ref::<String>(),
                new_val.try_downcast_ref::<String>()
            ) {
                println!("  \"{}\" -> \"{}\"", old_str, new_str);
            }
        }
    }

    Ok(())
}
```

Output:
```
Changed: email (Modified)
  "alice@old.com" -> "alice@new.com"
Changed: address.city (Modified)
  "NYC" -> "LA"
Changed: address.zip (Modified)
  "10001" -> "90001"
```

## API Layers

The library provides three levels of API:

### Level 1: Low-Level (Merkle only)

```rust
use hash_diff::{tree_hash, merkle_diff, Diff};

let m1 = tree_hash(&value1)?;
let m2 = tree_hash(&value2)?;

match merkle_diff(&m1, &m2) {
    Diff::Same => { /* no changes */ }
    Diff::Different(detail) => {
        for (path, change_type) in detail.changed_paths() {
            println!("{}: {:?}", path, change_type);
        }
    }
}
```

**Requirements**: `T: Serialize`
**Returns**: Changed paths as strings

### Level 2: Mid-Level (Path conversion)

```rust
use hash_diff::{tree_hash, merkle_diff, Diff};
use bevy_reflect::GetPath;

let diff = merkle_diff(&m1, &m2);
if let Diff::Different(detail) = diff {
    for (path, _) in detail.changed_paths() {
        // Convert to bevy_reflect path
        let reflect_path = path.to_reflect_path();

        // Manual field access
        let old_val = old.reflect_path(&reflect_path).ok();
        let new_val = new.reflect_path(&reflect_path).ok();
    }
}
```

**Requirements**: `T: Serialize + Reflect`
**Returns**: Custom handling of references

### Level 3: High-Level (diff_reflect)

```rust
use hash_diff::diff_reflect;

let changes = diff_reflect(&old, &new)?;

for change in changes {
    // Full access to path, change type, and references
    println!("{}: {:?}", change.path, change.change_type);
    // change.old: Option<&dyn PartialReflect>
    // change.new: Option<&dyn PartialReflect>
}
```

**Requirements**: `T: Serialize + Reflect`
**Returns**: Complete change information with references

## Path Format Mapping

| Our Format | bevy_reflect Format | Example |
|------------|---------------------|---------|
| `Field("name")` | `.name` | Struct field |
| `Index(0)` | `[0]` | Vec/Array element |
| `Field + Index` | `.items[0]` | Nested access |
| `Variant("Some")` | `.0` | Enum variant field |
| `MapKey("id")` | (not directly supported) | Map access |

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum TreeHashError {
    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("Path resolution failed: {0}")]
    PathResolution(String),

    #[error("Type mismatch at path {path}: expected {expected}, found {found}")]
    TypeMismatch {
        path: String,
        expected: String,
        found: String,
    },
}
```

## Design Decisions

### Why Serde + bevy_reflect?

| Approach | Pros | Cons |
|----------|------|------|
| Serde only | Ubiquitous, no extra deps | No field references |
| bevy_reflect only | Full reflection | Less common, no diff |
| Combined | Best of both | Two derive macros |

The combined approach provides:
- **Serde**: Efficient tree building, field name capture, wide adoption
- **bevy_reflect**: Runtime field access, type-erased references

### Why Built-in (not optional)?

Making bevy_reflect built-in rather than a feature flag:
1. **Simpler API**: One way to do things
2. **Better documentation**: All examples work out of the box
3. **Type coherence**: Avoids conditional trait implementations
4. **User experience**: No confusion about when to enable features

## Dependencies

```toml
[dependencies]
serde = "1.0"
bevy_reflect = "0.15"
thiserror = "1.0"
```

## Performance Considerations

1. **Merkle diff**: O(1) best case (matching digests), O(n) worst case
2. **Reflect access**: Small runtime cost for dynamic dispatch
3. **Memory**: Merkle tree stores field names (small overhead)

For performance-critical paths where reflection isn't needed, use the low-level `merkle_diff` API directly.
