# hash-diff Roadmap

## Phase 1: Bug Fixes and Foundation

### 1.1 Fix tuple struct derive macro
- **File**: `hash-diff-derive/src/derive.rs`
- **Issue**: `self.#field_idx` doesn't compile; needs `syn::Index`
- **Change**: Wrap field index with `syn::Index::from(field_idx)`

### 1.2 Remove or integrate unused StructHasher
- **File**: `hash-diff/src/hasher.rs`
- **Issue**: `StructHasher` is defined but never used by derive macro
- **Change**: Either remove it or refactor derive macro to use it

### 1.3 Improve error handling
- **Files**: `tree_hash.rs`, `derive.rs`
- **Issue**: Multiple `todo!()` panics on node type mismatch
- **Change**: Return proper errors or use `unreachable!()` with messages

### Phase 1 Tests

```rust
#[test]
fn test_tuple_struct_compiles() {
    #[derive(TreeHash)]
    struct Point(i32, i32);

    let p = Point(10, 20);
    let merkle = p.build_merkel();
    assert!(matches!(merkle.node, Node::Product(_)));
}

#[test]
fn test_named_struct() {
    #[derive(TreeHash)]
    struct Data { x: u32, y: String }

    let d = Data { x: 1, y: "test".into() };
    let merkle = d.build_merkel();
    assert!(matches!(merkle.node, Node::Product(ref p) if p.fields.len() == 2));
}

#[test]
fn test_unit_struct() {
    #[derive(TreeHash)]
    struct Unit;

    let u = Unit;
    let merkle = u.build_merkel();
    assert!(matches!(merkle.node, Node::Empty));
}
```

### Phase 1 Acceptance Criteria
- [ ] `cargo build` succeeds with no warnings
- [ ] `cargo test` passes all tests
- [ ] No `todo!()` panics in normal code paths
- [ ] Tuple structs like `struct Point(i32, i32)` derive correctly

---

## Phase 2: Enum Support

### 2.1 Add Sum node type
- **File**: `hash-diff/src/merkle.rs`
- **Tasks**:
  - [ ] Add `Node::Sum(NodeSum)` variant
  - [ ] Define `NodeSum { discriminant: u64, variant: Option<Box<Merkel>> }`
  - [ ] Implement `NodeSum::aggregate()` for hash computation

### 2.2 Implement derive macro for enums
- **File**: `hash-diff-derive/src/derive.rs`
- **Tasks**:
  - [ ] Handle `Data::Enum` case (currently `todo!()`)
  - [ ] Generate `build_merkel()` with match arms for each variant
  - [ ] Generate `tree_hash()` with discriminant hashing
  - [ ] Support unit variants (no inner data)
  - [ ] Support tuple variants (positional fields)
  - [ ] Support struct variants (named fields)

### 2.3 Add enum tests and examples
- **Tasks**:
  - [ ] Add unit tests for simple enums
  - [ ] Add unit tests for complex enums
  - [ ] Add example in `examples/`

### Phase 2 Tests

```rust
#[test]
fn test_unit_enum() {
    #[derive(TreeHash)]
    enum Status { Active, Inactive, Pending }

    let s1 = Status::Active;
    let s2 = Status::Inactive;

    let m1 = s1.build_merkel();
    let m2 = s2.build_merkel();

    assert!(matches!(m1.node, Node::Sum(_)));
    assert!(matches!(m2.node, Node::Sum(_)));
}

#[test]
fn test_unit_enum_different_variants_different_hash() {
    #[derive(TreeHash)]
    enum Status { Active, Inactive }

    let hasher: BuildHasherDefault<DefaultHasher> = Default::default();

    let mut m1 = Status::Active.build_merkel();
    let mut m2 = Status::Inactive.build_merkel();

    Status::Active.tree_hash(&mut m1, &hasher);
    Status::Inactive.tree_hash(&mut m2, &hasher);

    assert_ne!(m1.digest, m2.digest);
}

#[test]
fn test_tuple_variant() {
    #[derive(TreeHash)]
    enum Message { Text(String), Code(u32) }

    let msg = Message::Text("hello".into());
    let merkle = msg.build_merkel();

    assert!(matches!(merkle.node, Node::Sum(ref s) if s.variant.is_some()));
}

#[test]
fn test_struct_variant() {
    #[derive(TreeHash)]
    enum Event {
        Click { x: i32, y: i32 },
        Key { code: u32 },
    }

    let e = Event::Click { x: 10, y: 20 };
    let merkle = e.build_merkel();

    let Node::Sum(ref sum) = merkle.node else { panic!() };
    let inner = sum.variant.as_ref().unwrap();
    assert!(matches!(inner.node, Node::Product(ref p) if p.fields.len() == 2));
}

#[test]
fn test_mixed_enum() {
    #[derive(TreeHash)]
    enum Mixed {
        Empty,
        Single(u32),
        Pair(u32, String),
        Named { id: u64 },
    }

    // All variants should compile and produce valid merkle trees
    let _ = Mixed::Empty.build_merkel();
    let _ = Mixed::Single(1).build_merkel();
    let _ = Mixed::Pair(1, "a".into()).build_merkel();
    let _ = Mixed::Named { id: 1 }.build_merkel();
}

#[test]
fn test_same_variant_same_data_same_hash() {
    #[derive(TreeHash)]
    enum Value { Int(i32) }

    let hasher: BuildHasherDefault<DefaultHasher> = Default::default();

    let mut m1 = Value::Int(42).build_merkel();
    let mut m2 = Value::Int(42).build_merkel();

    Value::Int(42).tree_hash(&mut m1, &hasher);
    Value::Int(42).tree_hash(&mut m2, &hasher);

    assert_eq!(m1.digest, m2.digest);
}

#[test]
fn test_same_variant_different_data_different_hash() {
    #[derive(TreeHash)]
    enum Value { Int(i32) }

    let hasher: BuildHasherDefault<DefaultHasher> = Default::default();

    let mut m1 = Value::Int(1).build_merkel();
    let mut m2 = Value::Int(2).build_merkel();

    Value::Int(1).tree_hash(&mut m1, &hasher);
    Value::Int(2).tree_hash(&mut m2, &hasher);

    assert_ne!(m1.digest, m2.digest);
}
```

### Phase 2 Acceptance Criteria
- [ ] `#[derive(TreeHash)]` works on enums with unit variants
- [ ] `#[derive(TreeHash)]` works on enums with tuple variants
- [ ] `#[derive(TreeHash)]` works on enums with struct variants
- [ ] `#[derive(TreeHash)]` works on enums with mixed variant types
- [ ] Different variants produce different hashes
- [ ] Same variant with same data produces identical hashes
- [ ] Same variant with different data produces different hashes
- [ ] Nested enums (enum containing enum) work correctly

---

## Phase 3: Primitive Slice Optimization

### 3.1 Add PrimitiveSlice node type
- **File**: `hash-diff/src/merkle.rs`
- **Tasks**:
  - [ ] Add `Node::PrimitiveSlice` variant (leaf node, no children)

### 3.2 Add PrimitiveElement marker trait
- **File**: `hash-diff/src/tree_hash.rs`
- **Tasks**:
  - [ ] Define `pub trait PrimitiveElement {}`
  - [ ] Implement for all integer types: `u8`, `u16`, `u32`, `u64`, `u128`, `i8`, `i16`, `i32`, `i64`, `i128`
  - [ ] Consider adding `f32`, `f64`, `bool`, `char`

### 3.3 Specialize TreeHash for primitive slices
- **File**: `hash-diff/src/tree_hash.rs`
- **Tasks**:
  - [ ] Implement `TreeHash for [T] where T: PrimitiveElement`
    - `build_merkel()` returns `Node::PrimitiveSlice`
    - `tree_hash()` hashes entire slice as one unit
  - [ ] Keep existing `TreeHash for [T]` for non-primitive elements
  - [ ] Handle trait coherence (may need wrapper types or feature flags)

### 3.4 Add tests for slice behavior
- **Tasks**:
  - [ ] Test `Vec<u8>` produces `PrimitiveSlice` node
  - [ ] Test `Vec<MyStruct>` produces `Slice` node with children
  - [ ] Verify hash behavior matches expectations

### Phase 3 Tests

```rust
#[test]
fn test_u8_slice_is_primitive() {
    let data: Vec<u8> = vec![1, 2, 3, 4];
    let merkle = data.as_slice().build_merkel();
    assert!(matches!(merkle.node, Node::PrimitiveSlice));
}

#[test]
fn test_i32_slice_is_primitive() {
    let data: Vec<i32> = vec![1, 2, 3];
    let merkle = data.as_slice().build_merkel();
    assert!(matches!(merkle.node, Node::PrimitiveSlice));
}

#[test]
fn test_struct_slice_is_not_primitive() {
    #[derive(TreeHash)]
    struct Item { value: u32 }

    let data = vec![Item { value: 1 }, Item { value: 2 }];
    let merkle = data.as_slice().build_merkel();

    assert!(matches!(merkle.node, Node::Slice(ref s) if s.merkels.len() == 2));
}

#[test]
fn test_primitive_slice_no_children() {
    let data: Vec<u8> = vec![1, 2, 3];
    let merkle = data.as_slice().build_merkel();

    // PrimitiveSlice should have no child merkels
    match merkle.node {
        Node::PrimitiveSlice => (), // OK - leaf node
        Node::Slice(s) => panic!("Expected PrimitiveSlice, got Slice with {} children", s.merkels.len()),
        other => panic!("Unexpected node type: {:?}", other),
    }
}

#[test]
fn test_primitive_slice_hash_consistency() {
    let hasher: BuildHasherDefault<DefaultHasher> = Default::default();

    let data1: Vec<u8> = vec![1, 2, 3];
    let data2: Vec<u8> = vec![1, 2, 3];

    let mut m1 = data1.as_slice().build_merkel();
    let mut m2 = data2.as_slice().build_merkel();

    data1.as_slice().tree_hash(&mut m1, &hasher);
    data2.as_slice().tree_hash(&mut m2, &hasher);

    assert_eq!(m1.digest, m2.digest);
}

#[test]
fn test_primitive_slice_different_content_different_hash() {
    let hasher: BuildHasherDefault<DefaultHasher> = Default::default();

    let data1: Vec<u8> = vec![1, 2, 3];
    let data2: Vec<u8> = vec![1, 2, 4];

    let mut m1 = data1.as_slice().build_merkel();
    let mut m2 = data2.as_slice().build_merkel();

    data1.as_slice().tree_hash(&mut m1, &hasher);
    data2.as_slice().tree_hash(&mut m2, &hasher);

    assert_ne!(m1.digest, m2.digest);
}

#[test]
fn test_struct_with_byte_field() {
    #[derive(TreeHash)]
    struct Packet {
        header: u32,
        payload: Vec<u8>,
    }

    let p = Packet { header: 1, payload: vec![1, 2, 3] };
    let merkle = p.build_merkel();

    let Node::Product(ref prod) = merkle.node else { panic!() };
    assert!(matches!(prod.fields[1].node, Node::PrimitiveSlice));
}

#[test]
fn test_nested_struct_slice() {
    #[derive(TreeHash)]
    struct Inner { x: u32 }

    #[derive(TreeHash)]
    struct Outer { items: Vec<Inner> }

    let o = Outer { items: vec![Inner { x: 1 }, Inner { x: 2 }] };
    let merkle = o.build_merkel();

    let Node::Product(ref prod) = merkle.node else { panic!() };
    let Node::Slice(ref slice) = prod.fields[0].node else { panic!() };

    assert_eq!(slice.merkels.len(), 2);
    assert!(matches!(slice.merkels[0].node, Node::Product(_)));
}
```

### Phase 3 Acceptance Criteria
- [ ] `Vec<u8>` and `&[u8]` produce `Node::PrimitiveSlice`
- [ ] All integer slices (`Vec<i32>`, `&[u64]`, etc.) produce `Node::PrimitiveSlice`
- [ ] `Vec<CustomStruct>` produces `Node::Slice` with child merkels
- [ ] Primitive slices have no child nodes (true leaf)
- [ ] Hash of primitive slice changes when content changes
- [ ] Hash of primitive slice is consistent for identical content
- [ ] Struct containing `Vec<u8>` field works correctly
- [ ] No performance regression for non-primitive slices

---

## Phase 4: Core Diff Algorithm

### 4.1 Define diff result types
- **File**: `hash-diff/src/diff.rs`
- **Tasks**:
  - [ ] Define `Diff` enum: `Same`, `Different(DiffDetail)`
  - [ ] Define `DiffDetail` enum:
    - `Value` - leaf changed
    - `Fields(Vec<(usize, Diff)>)` - struct fields changed
    - `Variant { old_discriminant, new_discriminant, inner }` - enum changed
    - `Slice { added, removed, modified }` - slice elements changed

### 4.2 Implement core diff function
- **File**: `hash-diff/src/diff.rs`
- **Tasks**:
  - [ ] Implement `merkel_diff(old: &Merkel, new: &Merkel) -> Diff`
  - [ ] Fast path: return `Same` if digests match
  - [ ] Handle `Literal`, `Str`, `PrimitiveSlice` (leaf comparison)
  - [ ] Handle `Product` (recurse into fields)
  - [ ] Handle `Sum` (compare discriminant, then inner)
  - [ ] Handle `Empty` (always same if both empty)

### 4.3 Implement slice diffing
- **File**: `hash-diff/src/diff.rs`
- **Tasks**:
  - [ ] Handle same-length slices (element-by-element)
  - [ ] Handle different-length slices (detect adds/removes)
  - [ ] Consider LCS algorithm for reordering detection (optional)

### 4.4 Export and document diff API
- **File**: `hash-diff/src/lib.rs`
- **Tasks**:
  - [ ] Add `pub use diff::*;`
  - [ ] Add doc comments with examples

### 4.5 Add diff tests
- **Tasks**:
  - [ ] Test identical structures return `Same`
  - [ ] Test leaf changes detected
  - [ ] Test nested struct field changes
  - [ ] Test enum variant changes
  - [ ] Test slice modifications

### Phase 4 Tests

```rust
#[test]
fn test_identical_returns_same() {
    let hasher: BuildHasherDefault<DefaultHasher> = Default::default();

    #[derive(TreeHash)]
    struct Data { x: u32 }

    let d1 = Data { x: 42 };
    let d2 = Data { x: 42 };

    let mut m1 = d1.build_merkel();
    let mut m2 = d2.build_merkel();

    d1.tree_hash(&mut m1, &hasher);
    d2.tree_hash(&mut m2, &hasher);

    assert_eq!(merkel_diff(&m1, &m2), Diff::Same);
}

#[test]
fn test_leaf_change_detected() {
    let hasher: BuildHasherDefault<DefaultHasher> = Default::default();

    let mut m1 = 1u32.build_merkel();
    let mut m2 = 2u32.build_merkel();

    1u32.tree_hash(&mut m1, &hasher);
    2u32.tree_hash(&mut m2, &hasher);

    assert!(matches!(merkel_diff(&m1, &m2), Diff::Different(DiffDetail::Value)));
}

#[test]
fn test_struct_field_change_detected() {
    let hasher: BuildHasherDefault<DefaultHasher> = Default::default();

    #[derive(TreeHash)]
    struct Point { x: i32, y: i32 }

    let p1 = Point { x: 1, y: 2 };
    let p2 = Point { x: 1, y: 3 };  // y changed

    let mut m1 = p1.build_merkel();
    let mut m2 = p2.build_merkel();

    p1.tree_hash(&mut m1, &hasher);
    p2.tree_hash(&mut m2, &hasher);

    let diff = merkel_diff(&m1, &m2);

    match diff {
        Diff::Different(DiffDetail::Fields(fields)) => {
            assert_eq!(fields.len(), 1);
            assert_eq!(fields[0].0, 1);  // field index 1 (y) changed
        }
        other => panic!("Expected Fields diff, got {:?}", other),
    }
}

#[test]
fn test_nested_struct_change_detected() {
    let hasher: BuildHasherDefault<DefaultHasher> = Default::default();

    #[derive(TreeHash)]
    struct Inner { value: u32 }

    #[derive(TreeHash)]
    struct Outer { a: Inner, b: Inner }

    let o1 = Outer { a: Inner { value: 1 }, b: Inner { value: 2 } };
    let o2 = Outer { a: Inner { value: 1 }, b: Inner { value: 3 } };

    let mut m1 = o1.build_merkel();
    let mut m2 = o2.build_merkel();

    o1.tree_hash(&mut m1, &hasher);
    o2.tree_hash(&mut m2, &hasher);

    let diff = merkel_diff(&m1, &m2);

    // Should detect change in field 1 (b), and recursively in b's field 0
    match diff {
        Diff::Different(DiffDetail::Fields(fields)) => {
            assert_eq!(fields.len(), 1);
            assert_eq!(fields[0].0, 1);  // outer.b changed
        }
        other => panic!("Expected Fields diff, got {:?}", other),
    }
}

#[test]
fn test_enum_variant_change_detected() {
    let hasher: BuildHasherDefault<DefaultHasher> = Default::default();

    #[derive(TreeHash)]
    enum Status { On, Off }

    let mut m1 = Status::On.build_merkel();
    let mut m2 = Status::Off.build_merkel();

    Status::On.tree_hash(&mut m1, &hasher);
    Status::Off.tree_hash(&mut m2, &hasher);

    let diff = merkel_diff(&m1, &m2);

    match diff {
        Diff::Different(DiffDetail::Variant { .. }) => (),
        other => panic!("Expected Variant diff, got {:?}", other),
    }
}

#[test]
fn test_enum_inner_change_detected() {
    let hasher: BuildHasherDefault<DefaultHasher> = Default::default();

    #[derive(TreeHash)]
    enum Value { Int(i32) }

    let mut m1 = Value::Int(1).build_merkel();
    let mut m2 = Value::Int(2).build_merkel();

    Value::Int(1).tree_hash(&mut m1, &hasher);
    Value::Int(2).tree_hash(&mut m2, &hasher);

    let diff = merkel_diff(&m1, &m2);

    match diff {
        Diff::Different(DiffDetail::Variant { inner: Some(_), .. }) => (),
        other => panic!("Expected Variant diff with inner change, got {:?}", other),
    }
}

#[test]
fn test_slice_element_modified() {
    let hasher: BuildHasherDefault<DefaultHasher> = Default::default();

    #[derive(TreeHash)]
    struct Item { id: u32 }

    let v1 = vec![Item { id: 1 }, Item { id: 2 }];
    let v2 = vec![Item { id: 1 }, Item { id: 3 }];

    let mut m1 = v1.as_slice().build_merkel();
    let mut m2 = v2.as_slice().build_merkel();

    v1.as_slice().tree_hash(&mut m1, &hasher);
    v2.as_slice().tree_hash(&mut m2, &hasher);

    let diff = merkel_diff(&m1, &m2);

    match diff {
        Diff::Different(DiffDetail::Slice { modified, .. }) => {
            assert_eq!(modified.len(), 1);
            assert_eq!(modified[0].0, 1);  // index 1 modified
        }
        other => panic!("Expected Slice diff, got {:?}", other),
    }
}

#[test]
fn test_slice_element_added() {
    let hasher: BuildHasherDefault<DefaultHasher> = Default::default();

    #[derive(TreeHash)]
    struct Item { id: u32 }

    let v1 = vec![Item { id: 1 }];
    let v2 = vec![Item { id: 1 }, Item { id: 2 }];

    let mut m1 = v1.as_slice().build_merkel();
    let mut m2 = v2.as_slice().build_merkel();

    v1.as_slice().tree_hash(&mut m1, &hasher);
    v2.as_slice().tree_hash(&mut m2, &hasher);

    let diff = merkel_diff(&m1, &m2);

    match diff {
        Diff::Different(DiffDetail::Slice { added, .. }) => {
            assert!(added.contains(&1));  // index 1 added
        }
        other => panic!("Expected Slice diff with added, got {:?}", other),
    }
}

#[test]
fn test_slice_element_removed() {
    let hasher: BuildHasherDefault<DefaultHasher> = Default::default();

    #[derive(TreeHash)]
    struct Item { id: u32 }

    let v1 = vec![Item { id: 1 }, Item { id: 2 }];
    let v2 = vec![Item { id: 1 }];

    let mut m1 = v1.as_slice().build_merkel();
    let mut m2 = v2.as_slice().build_merkel();

    v1.as_slice().tree_hash(&mut m1, &hasher);
    v2.as_slice().tree_hash(&mut m2, &hasher);

    let diff = merkel_diff(&m1, &m2);

    match diff {
        Diff::Different(DiffDetail::Slice { removed, .. }) => {
            assert!(removed.contains(&1));  // index 1 removed
        }
        other => panic!("Expected Slice diff with removed, got {:?}", other),
    }
}

#[test]
fn test_primitive_slice_diff() {
    let hasher: BuildHasherDefault<DefaultHasher> = Default::default();

    let v1: Vec<u8> = vec![1, 2, 3];
    let v2: Vec<u8> = vec![1, 2, 4];

    let mut m1 = v1.as_slice().build_merkel();
    let mut m2 = v2.as_slice().build_merkel();

    v1.as_slice().tree_hash(&mut m1, &hasher);
    v2.as_slice().tree_hash(&mut m2, &hasher);

    // Primitive slices are leaves, so diff is just Value
    assert!(matches!(merkel_diff(&m1, &m2), Diff::Different(DiffDetail::Value)));
}

#[test]
fn test_fast_path_identical_hash() {
    let hasher: BuildHasherDefault<DefaultHasher> = Default::default();

    #[derive(TreeHash)]
    struct Large {
        a: u64, b: u64, c: u64, d: u64,
        e: String, f: Vec<u8>,
    }

    let data = Large {
        a: 1, b: 2, c: 3, d: 4,
        e: "test".into(),
        f: vec![1, 2, 3],
    };

    let mut m1 = data.build_merkel();
    let mut m2 = data.build_merkel();

    data.tree_hash(&mut m1, &hasher);
    data.tree_hash(&mut m2, &hasher);

    // Should return Same immediately without recursing
    assert_eq!(merkel_diff(&m1, &m2), Diff::Same);
}
```

### Phase 4 Acceptance Criteria
- [ ] `merkel_diff` returns `Same` when digests match (fast path)
- [ ] Leaf value changes return `Different(Value)`
- [ ] Struct field changes return `Different(Fields(...))` with correct indices
- [ ] Nested struct changes are detected recursively
- [ ] Enum variant changes return `Different(Variant { ... })`
- [ ] Enum inner value changes are detected
- [ ] Slice element modifications are detected with correct indices
- [ ] Slice element additions are detected
- [ ] Slice element removals are detected
- [ ] Primitive slice changes return `Different(Value)` (leaf behavior)
- [ ] `Diff` and `DiffDetail` implement `Debug`, `Clone`, `PartialEq`, `Eq`

---

## Phase 5: Polish and Release

### 5.1 Documentation
- [ ] Add crate-level documentation in `lib.rs`
- [ ] Add doc comments to all public types and functions
- [ ] Update examples to showcase all features

### 5.2 CI/CD
- [ ] Add GitHub Actions workflow
- [ ] Run tests on multiple Rust versions
- [ ] Add clippy and rustfmt checks

### 5.3 Publishing
- [ ] Fill out Cargo.toml metadata (license, repository, description)
- [ ] Publish `hash-diff-derive` to crates.io
- [ ] Publish `hash-diff` to crates.io

### Phase 5 Tests

```rust
#[test]
fn test_readme_example_compiles() {
    // The example from README should work
    use hash_diff::{TreeHash, merkel_diff, Diff};

    #[derive(TreeHash)]
    struct User {
        id: u64,
        name: String,
        tags: Vec<String>,
    }

    let user1 = User { id: 1, name: "Alice".into(), tags: vec!["admin".into()] };
    let user2 = User { id: 1, name: "Alice".into(), tags: vec!["admin".into(), "active".into()] };

    let hasher = std::hash::BuildHasherDefault::<std::collections::hash_map::DefaultHasher>::default();

    let mut m1 = user1.build_merkel();
    let mut m2 = user2.build_merkel();

    user1.tree_hash(&mut m1, &hasher);
    user2.tree_hash(&mut m2, &hasher);

    let diff = merkel_diff(&m1, &m2);
    assert!(matches!(diff, Diff::Different(_)));
}
```

### Phase 5 Acceptance Criteria
- [ ] All doc tests pass (`cargo test --doc`)
- [ ] `cargo clippy` passes with no warnings
- [ ] `cargo fmt --check` passes
- [ ] CI passes on Rust stable, beta, and nightly
- [ ] Crate metadata is complete (license, description, repository, keywords)
- [ ] Examples run successfully (`cargo run --example simple`)
- [ ] Public API has complete documentation
