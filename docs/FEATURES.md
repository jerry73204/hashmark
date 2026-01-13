# hash-diff Features

## Overview

hash-diff is a Rust library for efficient change detection using Merkle tree hashing. It combines:

- **Serde** for tree construction and field name tracking
- **bevy_reflect** for runtime field reference access

## Core Capabilities

### 1. Merkle Tree Hashing

Build a Merkle tree from any `Serialize` type:

```rust
use serde::Serialize;
use hash_diff::tree_hash;

#[derive(Serialize)]
struct User {
    name: String,
    age: u32,
}

let user = User { name: "Alice".into(), age: 30 };
let merkle = tree_hash(&user).unwrap();

println!("Root digest: {}", merkle.digest);
```

### 2. Efficient Diff Detection

Compare two Merkle trees with early termination:

```rust
use hash_diff::{tree_hash, merkle_diff, Diff};

let m1 = tree_hash(&old_value)?;
let m2 = tree_hash(&new_value)?;

match merkle_diff(&m1, &m2) {
    Diff::Same => println!("No changes"),
    Diff::Different(detail) => {
        for (path, change_type) in detail.changed_paths() {
            println!("{}: {:?}", path, change_type);
        }
    }
}
```

### 3. Human-Readable Paths

Changes are reported with field names, not indices:

```
address.city: Modified
address.zip: Modified
tags[2]: Added
```

### 4. Field Reference Access (via bevy_reflect)

Get actual references to changed fields:

```rust
use serde::Serialize;
use bevy_reflect::Reflect;
use hash_diff::diff_reflect;

#[derive(Serialize, Reflect)]
struct User {
    name: String,
    age: u32,
}

let old = User { name: "Alice".into(), age: 30 };
let new = User { name: "Alice".into(), age: 31 };

let changes = diff_reflect(&old, &new)?;

for change in changes {
    println!("Changed: {}", change.path);

    // Access actual values
    if let Some(old_val) = &change.old {
        if let Some(age) = old_val.try_downcast_ref::<u32>() {
            println!("  Old value: {}", age);
        }
    }
}
```

## Node Types

The Merkle tree uses these node types:

| Node Type | Description | Example |
|-----------|-------------|---------|
| `Leaf` | Primitive values | `u32`, `i64`, `bool`, `String` |
| `Struct` | Named fields | `struct User { name: String }` |
| `Seq` | Ordered elements | `Vec<T>`, arrays |
| `Enum` | Variant + data | `enum Status { Active, Inactive }` |
| `Map` | Key-value pairs | `HashMap<K, V>` |
| `Unit` | Unit type | `()` |
| `None` | Option::None | `None` |

## Change Types

The diff algorithm detects these change types:

| Change Type | Description |
|-------------|-------------|
| `Modified` | Value changed (same type) |
| `Added` | New element in sequence |
| `Removed` | Element removed from sequence |
| `VariantChanged` | Enum variant changed |
| `TypeChanged` | Incompatible type change |

## Supported Types

### Primitives

All standard numeric types:
- Unsigned: `u8`, `u16`, `u32`, `u64`, `u128`, `usize`
- Signed: `i8`, `i16`, `i32`, `i64`, `i128`, `isize`
- Float: `f32`, `f64`
- Other: `bool`, `char`

### Strings

- `String`
- `&str`

### Collections

- `Vec<T>`
- `[T; N]` (arrays)
- `HashMap<K, V>` / `BTreeMap<K, V>`
- `HashSet<T>` / `BTreeSet<T>`

### Option and Result

- `Option<T>`
- `Result<T, E>`

### Custom Types

Any type implementing `Serialize`:

```rust
#[derive(Serialize)]
struct MyType {
    field: String,
}
```

For field reference access, also derive `Reflect`:

```rust
#[derive(Serialize, Reflect)]
struct MyType {
    field: String,
}
```

## API Levels

### Level 1: Merkle Diff (paths only)

```rust
use hash_diff::{tree_hash, merkle_diff, Diff};

// Requires: T: Serialize
let changes = merkle_diff(&m1, &m2);
// Returns: Diff with string paths
```

### Level 2: Reflect Diff (with references)

```rust
use hash_diff::diff_reflect;

// Requires: T: Serialize + Reflect
let changes = diff_reflect(&old, &new)?;
// Returns: Vec<ReflectedChange> with &dyn PartialReflect
```

## Serde Attribute Support

hash-diff respects serde attributes:

```rust
#[derive(Serialize)]
struct User {
    #[serde(rename = "user_name")]
    name: String,

    #[serde(skip)]
    internal_id: u64,

    #[serde(default)]
    tags: Vec<String>,
}
```

## Performance

### Diff Algorithm Complexity

- **Best case**: O(1) - Root digests match, no recursion needed
- **Worst case**: O(n) - All nodes differ, full tree traversal

### Memory Usage

- Merkle tree stores field names for readable diffs
- Digests are `u64` (8 bytes per node)

### When to Use Each API

| Use Case | API | Why |
|----------|-----|-----|
| Simple change detection | `merkle_diff` | Lower overhead |
| Need field references | `diff_reflect` | Access actual values |
| Performance critical | `merkle_diff` | No reflect overhead |
| Value inspection | `diff_reflect` | Downcast to concrete types |

## Dependencies

```toml
[dependencies]
hash-diff = "0.1"
serde = { version = "1.0", features = ["derive"] }
bevy_reflect = { version = "0.15", features = ["derive"] }  # for diff_reflect
```

## Example: Complete Workflow

```rust
use serde::Serialize;
use bevy_reflect::Reflect;
use hash_diff::{tree_hash, merkle_diff, diff_reflect, Diff, ChangeType};

#[derive(Serialize, Reflect)]
struct Config {
    database_url: String,
    max_connections: u32,
    features: Vec<String>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let old_config = Config {
        database_url: "postgres://localhost/db".into(),
        max_connections: 10,
        features: vec!["auth".into(), "logging".into()],
    };

    let new_config = Config {
        database_url: "postgres://localhost/db".into(),
        max_connections: 20,  // Changed
        features: vec!["auth".into(), "logging".into(), "metrics".into()],  // Added
    };

    // Option 1: Just detect changes (paths only)
    let m1 = tree_hash(&old_config)?;
    let m2 = tree_hash(&new_config)?;

    if let Diff::Different(detail) = merkle_diff(&m1, &m2) {
        println!("Changes detected:");
        for (path, change_type) in detail.changed_paths() {
            println!("  {}: {:?}", path, change_type);
        }
    }

    // Option 2: Get field references
    let changes = diff_reflect(&old_config, &new_config)?;

    println!("\nDetailed changes:");
    for change in &changes {
        match change.change_type {
            ChangeType::Modified => {
                println!("Modified: {}", change.path);
                // Access old and new values
            }
            ChangeType::Added => {
                println!("Added: {}", change.path);
                // Access new value only
            }
            _ => {}
        }
    }

    Ok(())
}
```

Output:
```
Changes detected:
  max_connections: Modified
  features[2]: Added

Detailed changes:
Modified: max_connections
Added: features[2]
```
