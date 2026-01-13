# hash-diff Roadmap

## Completed Phases

### Phase 1-5: Serde Migration (Complete)

The library has migrated from a custom `TreeHash` derive macro to a serde-based approach. This provides:

- Field name tracking via serde's `Serializer` trait
- Compatibility with any `Serialize` type
- Support for all serde attributes (`#[serde(rename)]`, `#[serde(skip)]`, etc.)
- Human-readable diff paths (e.g., `address.city` instead of field indices)

**Current API:**
```rust
use serde::Serialize;
use hash_diff::{tree_hash, merkle_diff, Diff};

#[derive(Serialize)]
struct User {
    name: String,
    address: Address,
}

let m1 = tree_hash(&old_user)?;
let m2 = tree_hash(&new_user)?;

match merkle_diff(&m1, &m2) {
    Diff::Same => println!("No changes"),
    Diff::Different(detail) => {
        for (path, change_type) in detail.changed_paths() {
            println!("{}: {:?}", path, change_type);
        }
    }
}
```

---

## Phase 6: bevy_reflect Integration

Add runtime field reference access using bevy_reflect. This enables getting actual `&dyn PartialReflect` references to changed fields, not just string paths.

### 6.1 Add bevy_reflect dependency

- **File**: `hash-diff/Cargo.toml`
- **Tasks**:
  - [ ] Add `bevy_reflect = "0.15"` to dependencies
  - [ ] Update dev-dependencies for testing

### 6.2 Implement path conversion

- **File**: `hash-diff/src/path.rs`
- **Tasks**:
  - [ ] Add `to_reflect_path(&self) -> String` method to `FieldPath`
  - [ ] Handle `Field(name)` -> `.name`
  - [ ] Handle `Index(n)` -> `[n]`
  - [ ] Handle `Variant(name)` -> appropriate bevy_reflect syntax
  - [ ] Handle `MapKey(key)` -> error or best-effort conversion
  - [ ] Add unit tests for path conversion

### 6.3 Define ReflectedChange type

- **File**: `hash-diff/src/reflect.rs` (new)
- **Tasks**:
  - [ ] Create `ReflectedChange<'a>` struct with:
    - `path: FieldPath`
    - `change_type: ChangeType`
    - `old: Option<&'a dyn PartialReflect>`
    - `new: Option<&'a dyn PartialReflect>`
  - [ ] Implement `Debug` for `ReflectedChange`

### 6.4 Implement diff_reflect function

- **File**: `hash-diff/src/reflect.rs`
- **Tasks**:
  - [ ] Implement `diff_reflect<T: Serialize + Reflect>(old: &T, new: &T) -> Result<Vec<ReflectedChange>, TreeHashError>`
  - [ ] Build merkle trees via `tree_hash`
  - [ ] Compute diff via `merkle_diff`
  - [ ] For each changed path, resolve references via `reflect_path`
  - [ ] Handle path resolution failures gracefully

### 6.5 Export reflect module

- **File**: `hash-diff/src/lib.rs`
- **Tasks**:
  - [ ] Add `mod reflect;`
  - [ ] Add `pub use reflect::{diff_reflect, ReflectedChange};`
  - [ ] Re-export `bevy_reflect::PartialReflect` for convenience

### 6.6 Update error types

- **File**: `hash-diff/src/error.rs`
- **Tasks**:
  - [ ] Add `PathResolution(String)` variant to `TreeHashError`
  - [ ] Add `ReflectAccess { path: String, reason: String }` variant

### Phase 6 Tests

```rust
use serde::Serialize;
use bevy_reflect::Reflect;
use hash_diff::{diff_reflect, ChangeType};

#[test]
fn test_diff_reflect_basic() {
    #[derive(Serialize, Reflect)]
    struct Data {
        value: u32,
    }

    let old = Data { value: 1 };
    let new = Data { value: 2 };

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
fn test_diff_reflect_nested() {
    #[derive(Serialize, Reflect)]
    struct Inner {
        x: i32,
    }

    #[derive(Serialize, Reflect)]
    struct Outer {
        inner: Inner,
        name: String,
    }

    let old = Outer {
        inner: Inner { x: 10 },
        name: "test".into(),
    };
    let new = Outer {
        inner: Inner { x: 20 },
        name: "test".into(),
    };

    let changes = diff_reflect(&old, &new).unwrap();

    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].path.to_string(), "inner.x");
}

#[test]
fn test_diff_reflect_vec() {
    #[derive(Serialize, Reflect)]
    struct Container {
        items: Vec<u32>,
    }

    let old = Container { items: vec![1, 2] };
    let new = Container { items: vec![1, 2, 3] };

    let changes = diff_reflect(&old, &new).unwrap();

    // Should detect the added element
    assert!(changes.iter().any(|c| c.change_type == ChangeType::Added));
}

#[test]
fn test_diff_reflect_no_changes() {
    #[derive(Serialize, Reflect)]
    struct Data {
        value: u32,
    }

    let old = Data { value: 42 };
    let new = Data { value: 42 };

    let changes = diff_reflect(&old, &new).unwrap();

    assert!(changes.is_empty());
}

#[test]
fn test_path_to_reflect_path() {
    use hash_diff::{FieldPath, PathSegment};

    // Field access
    let path = FieldPath::new(vec![PathSegment::Field("name".into())]);
    assert_eq!(path.to_reflect_path(), ".name");

    // Nested field
    let path = FieldPath::new(vec![
        PathSegment::Field("address".into()),
        PathSegment::Field("city".into()),
    ]);
    assert_eq!(path.to_reflect_path(), ".address.city");

    // Array index
    let path = FieldPath::new(vec![
        PathSegment::Field("items".into()),
        PathSegment::Index(0),
    ]);
    assert_eq!(path.to_reflect_path(), ".items[0]");

    // Complex path
    let path = FieldPath::new(vec![
        PathSegment::Field("users".into()),
        PathSegment::Index(2),
        PathSegment::Field("address".into()),
        PathSegment::Field("city".into()),
    ]);
    assert_eq!(path.to_reflect_path(), ".users[2].address.city");
}

#[test]
fn test_diff_reflect_downcast() {
    #[derive(Serialize, Reflect)]
    struct User {
        name: String,
        age: u32,
    }

    let old = User { name: "Alice".into(), age: 30 };
    let new = User { name: "Alice".into(), age: 31 };

    let changes = diff_reflect(&old, &new).unwrap();

    assert_eq!(changes.len(), 1);

    let change = &changes[0];
    let old_age = change.old.unwrap().try_downcast_ref::<u32>().unwrap();
    let new_age = change.new.unwrap().try_downcast_ref::<u32>().unwrap();

    assert_eq!(*old_age, 30);
    assert_eq!(*new_age, 31);
}

#[test]
fn test_diff_reflect_option() {
    #[derive(Serialize, Reflect)]
    struct Data {
        value: Option<String>,
    }

    let old = Data { value: None };
    let new = Data { value: Some("hello".into()) };

    let changes = diff_reflect(&old, &new).unwrap();

    assert!(!changes.is_empty());
}

#[test]
fn test_diff_reflect_enum() {
    #[derive(Serialize, Reflect)]
    enum Status {
        Active,
        Inactive,
    }

    #[derive(Serialize, Reflect)]
    struct User {
        status: Status,
    }

    let old = User { status: Status::Active };
    let new = User { status: Status::Inactive };

    let changes = diff_reflect(&old, &new).unwrap();

    assert!(!changes.is_empty());
    assert!(changes.iter().any(|c| c.change_type == ChangeType::VariantChanged));
}
```

### Phase 6 Acceptance Criteria

- [ ] `bevy_reflect` is a required dependency (not feature-gated)
- [ ] `FieldPath::to_reflect_path()` correctly converts all path segment types
- [ ] `diff_reflect()` returns `Vec<ReflectedChange>` with valid references
- [ ] Can downcast `&dyn PartialReflect` to concrete types
- [ ] Empty `Vec` returned when no changes detected
- [ ] Path resolution failures are handled gracefully (not panics)
- [ ] All existing tests continue to pass
- [ ] New reflect tests pass

---

## Phase 7: Documentation and Examples

### 7.1 Update crate documentation

- **File**: `hash-diff/src/lib.rs`
- **Tasks**:
  - [ ] Update module-level docs with reflect examples
  - [ ] Document all public types and functions
  - [ ] Add doc tests for `diff_reflect`

### 7.2 Create reflect example

- **File**: `hash-diff/examples/reflect.rs`
- **Tasks**:
  - [ ] Demonstrate `diff_reflect` usage
  - [ ] Show downcasting to concrete types
  - [ ] Show handling of nested structs
  - [ ] Show handling of collections

### 7.3 Update existing example

- **File**: `hash-diff/examples/simple.rs`
- **Tasks**:
  - [ ] Add `Reflect` derive to existing types
  - [ ] Demonstrate both `merkle_diff` and `diff_reflect`
  - [ ] Show the difference between path strings and actual references

### Phase 7 Acceptance Criteria

- [ ] All public items have documentation
- [ ] Doc tests pass
- [ ] `reflect.rs` example compiles and runs
- [ ] `simple.rs` example updated with reflect usage

---

## Phase 8: Edge Cases and Polish

### 8.1 Handle complex types

- **Tasks**:
  - [ ] Test and handle `HashMap` / `BTreeMap`
  - [ ] Test and handle `HashSet` / `BTreeSet`
  - [ ] Test and handle tuple structs
  - [ ] Test and handle unit structs
  - [ ] Test and handle newtype wrappers

### 8.2 Path resolution edge cases

- **Tasks**:
  - [ ] Handle enum variant data access
  - [ ] Handle Option::Some inner access
  - [ ] Handle map key access (may not be fully supported)
  - [ ] Document limitations

### 8.3 Performance optimization

- **Tasks**:
  - [ ] Benchmark `diff_reflect` vs `merkle_diff`
  - [ ] Consider lazy path resolution
  - [ ] Profile memory usage

### Phase 8 Acceptance Criteria

- [ ] All standard library collections work correctly
- [ ] Edge cases are documented
- [ ] Performance is acceptable for typical use cases
- [ ] No panics on malformed paths

---

## Future Considerations

### Potential Phase 9: Mutable Access

```rust
/// Get mutable references to changed fields
pub fn diff_reflect_mut<T>(
    old: &mut T,
    new: &mut T,
) -> Result<Vec<ReflectedChangeMut>, TreeHashError>
where
    T: Serialize + Reflect;
```

### Potential Phase 10: Change Application

```rust
/// Apply changes from one value to another
pub fn apply_changes<T>(
    target: &mut T,
    changes: &[ReflectedChange],
) -> Result<(), ApplyError>
where
    T: Reflect;
```

### Potential Phase 11: Schema Extraction

```rust
/// Extract type schema for documentation or codegen
pub fn extract_schema<T>() -> Schema
where
    T: Reflect;
```
