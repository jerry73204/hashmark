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
