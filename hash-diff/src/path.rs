use std::fmt::{Display, Formatter};

/// A path to a field in a data structure.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FieldPath {
    segments: Vec<PathSegment>,
}

/// A segment in a field path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathSegment {
    /// Struct field name
    Field(String),
    /// Array/Vec index
    Index(usize),
    /// Enum variant name
    Variant(String),
    /// Map key
    MapKey(String),
}

impl FieldPath {
    pub fn new() -> Self {
        Self {
            segments: Vec::new(),
        }
    }

    pub fn push(&mut self, segment: PathSegment) {
        self.segments.push(segment);
    }

    pub fn pop(&mut self) -> Option<PathSegment> {
        self.segments.pop()
    }

    pub fn field(mut self, name: impl Into<String>) -> Self {
        self.segments.push(PathSegment::Field(name.into()));
        self
    }

    pub fn index(mut self, idx: usize) -> Self {
        self.segments.push(PathSegment::Index(idx));
        self
    }

    pub fn variant(mut self, name: impl Into<String>) -> Self {
        self.segments.push(PathSegment::Variant(name.into()));
        self
    }

    pub fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }

    pub fn segments(&self) -> &[PathSegment] {
        &self.segments
    }

    /// Convert this path to bevy_reflect's path format.
    ///
    /// # Examples
    ///
    /// ```
    /// use hash_diff::{FieldPath, PathSegment};
    ///
    /// let path = FieldPath::new().field("address").field("city");
    /// assert_eq!(path.to_reflect_path(), ".address.city");
    ///
    /// let path = FieldPath::new().field("items").index(0);
    /// assert_eq!(path.to_reflect_path(), ".items[0]");
    /// ```
    pub fn to_reflect_path(&self) -> String {
        let mut result = String::new();

        for segment in &self.segments {
            match segment {
                PathSegment::Field(name) => {
                    result.push('.');
                    result.push_str(name);
                }
                PathSegment::Index(idx) => {
                    result.push('[');
                    result.push_str(&idx.to_string());
                    result.push(']');
                }
                PathSegment::Variant(name) => {
                    // For enum variants in bevy_reflect, we access the data
                    // Using the variant name as a field accessor
                    result.push('.');
                    result.push_str(name);
                }
                PathSegment::MapKey(key) => {
                    // bevy_reflect doesn't directly support map key access by string
                    // We use a best-effort approach with hash map index syntax
                    // Note: This may not work for all map types
                    result.push_str(".get(\"");
                    result.push_str(key);
                    result.push_str("\")");
                }
            }
        }

        result
    }

    /// Create a FieldPath from a vector of segments.
    pub fn from_segments(segments: Vec<PathSegment>) -> Self {
        Self { segments }
    }
}

impl Display for FieldPath {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for (i, seg) in self.segments.iter().enumerate() {
            match seg {
                PathSegment::Field(name) => {
                    if i > 0 {
                        write!(f, ".")?;
                    }
                    write!(f, "{}", name)?;
                }
                PathSegment::Index(idx) => write!(f, "[{}]", idx)?,
                PathSegment::Variant(name) => {
                    if i > 0 {
                        write!(f, "::")?;
                    }
                    write!(f, "{}", name)?;
                }
                PathSegment::MapKey(key) => write!(f, "{{{}}}", key)?,
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_path_display() {
        let path = FieldPath::new()
            .field("user")
            .field("addresses")
            .index(0)
            .field("city");

        assert_eq!(path.to_string(), "user.addresses[0].city");
    }

    #[test]
    fn test_variant_path() {
        let path = FieldPath::new().variant("Some").field("value");

        assert_eq!(path.to_string(), "Some.value");
    }

    #[test]
    fn test_to_reflect_path_field() {
        let path = FieldPath::new().field("name");
        assert_eq!(path.to_reflect_path(), ".name");
    }

    #[test]
    fn test_to_reflect_path_nested() {
        let path = FieldPath::new().field("address").field("city");
        assert_eq!(path.to_reflect_path(), ".address.city");
    }

    #[test]
    fn test_to_reflect_path_index() {
        let path = FieldPath::new().field("items").index(0);
        assert_eq!(path.to_reflect_path(), ".items[0]");
    }

    #[test]
    fn test_to_reflect_path_complex() {
        let path = FieldPath::new()
            .field("users")
            .index(2)
            .field("address")
            .field("city");
        assert_eq!(path.to_reflect_path(), ".users[2].address.city");
    }

    #[test]
    fn test_to_reflect_path_variant() {
        let path = FieldPath::new().variant("Some").field("value");
        assert_eq!(path.to_reflect_path(), ".Some.value");
    }
}
