# hash-diff Features

## Overview

hash-diff builds Merkle tree representations of Rust data structures, enabling efficient change detection by comparing hashes rather than deep equality checks.

## Core Concepts

### Merkle Tree Structure

Each value produces a `Merkel` node containing:
- **digest**: A `u64` hash summarizing the node and all its children
- **node**: The structural representation of the data

### Node Types

| Node Type        | Description                         | Use Case                               |
|------------------|-------------------------------------|----------------------------------------|
| `Literal`        | Leaf node for primitives            | `u8`, `i32`, `u64`, etc.               |
| `Str`            | Leaf node for strings               | `String`, `&str`                       |
| `PrimitiveSlice` | Leaf node for byte/primitive arrays | `Vec<u8>`, `&[i32]`                    |
| `Product`        | Internal node with ordered children | Structs (named, tuple, unit)           |
| `Slice`          | Internal node with dynamic children | `Vec<T>`, `&[T]` for non-primitive `T` |
| `Sum`            | Internal node for variants          | Enums                                  |
| `Empty`          | Leaf node with no data              | Unit types                             |

## Supported Types

### Primitives

All integer types are supported as leaf nodes:

```rust
u8, u16, u32, u64, u128
i8, i16, i32, i64, i128
```

### Strings

```rust
String
&str
```

### Collections

**Primitive slices** (hashed as a single leaf):
```rust
Vec<u8>, &[u8]
Vec<i32>, &[i32]
// ... any Vec<T> or &[T] where T is a primitive
```

**Non-primitive slices** (each element becomes a child node):
```rust
Vec<MyStruct>
&[ComplexType]
```

### Structs

Derive `TreeHash` on any struct:

```rust
#[derive(TreeHash)]
struct NamedFields {
    id: u32,
    name: String,
}

#[derive(TreeHash)]
struct TupleFields(u32, String);

#[derive(TreeHash)]
struct Unit;
```

### Enums

Derive `TreeHash` on enums with any variant type:

```rust
#[derive(TreeHash)]
enum Message {
    // Unit variant
    Ping,

    // Tuple variant
    Text(String),

    // Struct variant
    Data { id: u32, payload: Vec<u8> },
}
```

## TreeHash Trait

```rust
pub trait TreeHash {
    /// Build the Merkle tree structure (without computing hashes)
    fn build_merkel(&self) -> Merkel;

    /// Compute hashes for all nodes in the tree
    fn tree_hash<B>(&self, merkel: &mut Merkel, build_hasher: &B)
    where
        B: BuildHasher;
}
```

### Usage Pattern

```rust
use hash_diff::TreeHash;
use std::hash::{BuildHasherDefault, DefaultHasher};

#[derive(TreeHash)]
struct Data {
    value: u32,
    name: String,
}

fn main() {
    let data = Data { value: 42, name: "test".into() };

    // 1. Build the tree structure
    let mut merkle = data.build_merkel();

    // 2. Compute hashes
    let hasher: BuildHasherDefault<DefaultHasher> = Default::default();
    data.tree_hash(&mut merkle, &hasher);

    // 3. Use the root digest for comparison
    println!("Root hash: {}", merkle.digest);
}
```

## Diff Algorithm

Compare two Merkle trees to find what changed:

```rust
use hash_diff::{merkel_diff, Diff};

let diff = merkel_diff(&old_merkle, &new_merkle);

match diff {
    Diff::Same => println!("No changes"),
    Diff::Different(detail) => println!("Changed: {:?}", detail),
}
```

### Diff Results

| DiffDetail                           | Meaning                                  |
|--------------------------------------|------------------------------------------|
| `Value`                              | Leaf value changed                       |
| `Fields(Vec<(usize, Diff)>)`         | Struct field(s) changed (with indices)   |
| `Variant { ... }`                    | Enum discriminant or inner value changed |
| `Slice { added, removed, modified }` | Slice elements changed                   |

### Performance

The diff algorithm provides early termination:
- If root hashes match, return `Same` immediately (O(1))
- Only recurse into subtrees where hashes differ
- Best case: O(1), Worst case: O(n) where n = number of nodes
