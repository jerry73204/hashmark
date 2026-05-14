use crate::{
    error::TreeHashError,
    merkle::{LeafType, Merkle},
};
use serde::{ser, Serialize};

/// Compute the Merkle tree hash of a value.
pub fn tree_hash<T: Serialize>(value: &T) -> Result<Merkle, TreeHashError> {
    value.serialize(TreeHashSerializer)
}

pub struct TreeHashSerializer;

impl ser::Serializer for TreeHashSerializer {
    type Ok = Merkle;
    type Error = TreeHashError;

    type SerializeSeq = SeqSerializer;
    type SerializeTuple = SeqSerializer;
    type SerializeTupleStruct = SeqSerializer;
    type SerializeTupleVariant = TupleVariantSerializer;
    type SerializeMap = MapSerializer;
    type SerializeStruct = StructSerializer;
    type SerializeStructVariant = StructVariantSerializer;

    fn serialize_bool(self, v: bool) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::leaf(v, LeafType::Bool))
    }

    fn serialize_i8(self, v: i8) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::leaf(v, LeafType::I8))
    }

    fn serialize_i16(self, v: i16) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::leaf(v, LeafType::I16))
    }

    fn serialize_i32(self, v: i32) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::leaf(v, LeafType::I32))
    }

    fn serialize_i64(self, v: i64) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::leaf(v, LeafType::I64))
    }

    fn serialize_i128(self, v: i128) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::leaf(v, LeafType::I128))
    }

    fn serialize_u8(self, v: u8) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::leaf(v, LeafType::U8))
    }

    fn serialize_u16(self, v: u16) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::leaf(v, LeafType::U16))
    }

    fn serialize_u32(self, v: u32) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::leaf(v, LeafType::U32))
    }

    fn serialize_u64(self, v: u64) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::leaf(v, LeafType::U64))
    }

    fn serialize_u128(self, v: u128) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::leaf(v, LeafType::U128))
    }

    fn serialize_f32(self, v: f32) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::leaf(v.to_bits(), LeafType::F32))
    }

    fn serialize_f64(self, v: f64) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::leaf(v.to_bits(), LeafType::F64))
    }

    fn serialize_char(self, v: char) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::leaf(v, LeafType::Char))
    }

    fn serialize_str(self, v: &str) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::leaf(v, LeafType::Str))
    }

    fn serialize_bytes(self, v: &[u8]) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::leaf(v, LeafType::Bytes))
    }

    fn serialize_none(self) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::none())
    }

    fn serialize_some<T: ?Sized + Serialize>(self, value: &T) -> Result<Self::Ok, Self::Error> {
        // Wrap in an enum-like structure
        let inner = value.serialize(TreeHashSerializer)?;
        Ok(Merkle::enum_node("Option", "Some", 1, Some(inner)))
    }

    fn serialize_unit(self) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::unit())
    }

    fn serialize_unit_struct(self, name: &'static str) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::struct_node(name, vec![]))
    }

    fn serialize_unit_variant(
        self,
        name: &'static str,
        variant_index: u32,
        variant: &'static str,
    ) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::enum_node(name, variant, variant_index, None))
    }

    fn serialize_newtype_struct<T: ?Sized + Serialize>(
        self,
        name: &'static str,
        value: &T,
    ) -> Result<Self::Ok, Self::Error> {
        let inner = value.serialize(TreeHashSerializer)?;
        Ok(Merkle::struct_node(name, vec![("0".to_string(), inner)]))
    }

    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        name: &'static str,
        variant_index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<Self::Ok, Self::Error> {
        let inner = value.serialize(TreeHashSerializer)?;
        Ok(Merkle::enum_node(name, variant, variant_index, Some(inner)))
    }

    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
        Ok(SeqSerializer {
            elements: Vec::with_capacity(len.unwrap_or(0)),
        })
    }

    fn serialize_tuple(self, len: usize) -> Result<Self::SerializeTuple, Self::Error> {
        Ok(SeqSerializer {
            elements: Vec::with_capacity(len),
        })
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleStruct, Self::Error> {
        Ok(SeqSerializer {
            elements: Vec::with_capacity(len),
        })
    }

    fn serialize_tuple_variant(
        self,
        name: &'static str,
        variant_index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleVariant, Self::Error> {
        Ok(TupleVariantSerializer {
            name: name.to_string(),
            variant: variant.to_string(),
            variant_index,
            elements: Vec::with_capacity(len),
        })
    }

    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
        Ok(MapSerializer {
            entries: Vec::with_capacity(len.unwrap_or(0)),
            current_key: None,
        })
    }

    fn serialize_struct(
        self,
        name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error> {
        Ok(StructSerializer {
            name: name.to_string(),
            fields: Vec::with_capacity(len),
        })
    }

    fn serialize_struct_variant(
        self,
        name: &'static str,
        variant_index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStructVariant, Self::Error> {
        Ok(StructVariantSerializer {
            name: name.to_string(),
            variant: variant.to_string(),
            variant_index,
            fields: Vec::with_capacity(len),
        })
    }
}

pub struct SeqSerializer {
    elements: Vec<Merkle>,
}

impl ser::SerializeSeq for SeqSerializer {
    type Ok = Merkle;
    type Error = TreeHashError;

    fn serialize_element<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Self::Error> {
        self.elements.push(value.serialize(TreeHashSerializer)?);
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::seq_node(self.elements))
    }
}

impl ser::SerializeTuple for SeqSerializer {
    type Ok = Merkle;
    type Error = TreeHashError;

    fn serialize_element<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Self::Error> {
        self.elements.push(value.serialize(TreeHashSerializer)?);
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::seq_node(self.elements))
    }
}

impl ser::SerializeTupleStruct for SeqSerializer {
    type Ok = Merkle;
    type Error = TreeHashError;

    fn serialize_field<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Self::Error> {
        self.elements.push(value.serialize(TreeHashSerializer)?);
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::seq_node(self.elements))
    }
}

pub struct TupleVariantSerializer {
    name: String,
    variant: String,
    variant_index: u32,
    elements: Vec<Merkle>,
}

impl ser::SerializeTupleVariant for TupleVariantSerializer {
    type Ok = Merkle;
    type Error = TreeHashError;

    fn serialize_field<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Self::Error> {
        self.elements.push(value.serialize(TreeHashSerializer)?);
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        let inner = Merkle::seq_node(self.elements);
        Ok(Merkle::enum_node(
            self.name,
            self.variant,
            self.variant_index,
            Some(inner),
        ))
    }
}

pub struct MapSerializer {
    entries: Vec<(String, Merkle)>,
    current_key: Option<String>,
}

impl ser::SerializeMap for MapSerializer {
    type Ok = Merkle;
    type Error = TreeHashError;

    fn serialize_key<T: ?Sized + Serialize>(&mut self, key: &T) -> Result<(), Self::Error> {
        // Serialize key to string for consistent handling
        let key_merkle = key.serialize(TreeHashSerializer)?;
        // Use digest as string representation for non-string keys
        self.current_key = Some(format!("{}", key_merkle.digest));
        Ok(())
    }

    fn serialize_value<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Self::Error> {
        let key = self.current_key.take().expect("serialize_key not called");
        let value_merkle = value.serialize(TreeHashSerializer)?;
        self.entries.push((key, value_merkle));
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::map_node(self.entries))
    }
}

pub struct StructSerializer {
    name: String,
    fields: Vec<(String, Merkle)>,
}

impl ser::SerializeStruct for StructSerializer {
    type Ok = Merkle;
    type Error = TreeHashError;

    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<(), Self::Error> {
        let merkle = value.serialize(TreeHashSerializer)?;
        self.fields.push((key.to_string(), merkle));
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(Merkle::struct_node(self.name, self.fields))
    }
}

pub struct StructVariantSerializer {
    name: String,
    variant: String,
    variant_index: u32,
    fields: Vec<(String, Merkle)>,
}

impl ser::SerializeStructVariant for StructVariantSerializer {
    type Ok = Merkle;
    type Error = TreeHashError;

    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<(), Self::Error> {
        let merkle = value.serialize(TreeHashSerializer)?;
        self.fields.push((key.to_string(), merkle));
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        let inner = Merkle::struct_node(&self.variant, self.fields);
        Ok(Merkle::enum_node(
            self.name,
            self.variant,
            self.variant_index,
            Some(inner),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Serialize;

    #[test]
    fn test_primitive_hash() {
        let m1 = tree_hash(&42u32).unwrap();
        let m2 = tree_hash(&42u32).unwrap();
        let m3 = tree_hash(&43u32).unwrap();

        assert_eq!(m1.digest, m2.digest);
        assert_ne!(m1.digest, m3.digest);
    }

    #[test]
    fn test_string_hash() {
        let m1 = tree_hash(&"hello").unwrap();
        let m2 = tree_hash(&"hello").unwrap();
        let m3 = tree_hash(&"world").unwrap();

        assert_eq!(m1.digest, m2.digest);
        assert_ne!(m1.digest, m3.digest);
    }

    #[test]
    fn test_struct_hash() {
        #[derive(Serialize)]
        struct Point {
            x: i32,
            y: i32,
        }

        let p1 = Point { x: 1, y: 2 };
        let p2 = Point { x: 1, y: 2 };
        let p3 = Point { x: 1, y: 3 };

        let m1 = tree_hash(&p1).unwrap();
        let m2 = tree_hash(&p2).unwrap();
        let m3 = tree_hash(&p3).unwrap();

        assert_eq!(m1.digest, m2.digest);
        assert_ne!(m1.digest, m3.digest);

        // Check field names are preserved
        if let crate::merkle::Node::Struct(s) = &m1.node {
            assert_eq!(s.name, "Point");
            assert_eq!(s.fields[0].0, "x");
            assert_eq!(s.fields[1].0, "y");
        } else {
            panic!("Expected Struct node");
        }
    }

    #[test]
    fn test_enum_hash() {
        #[derive(Serialize)]
        enum Status {
            Active,
            Inactive,
            Suspended { reason: String },
        }

        let s1 = Status::Active;
        let s2 = Status::Active;
        let s3 = Status::Inactive;
        let s4 = Status::Suspended {
            reason: "test".into(),
        };

        let m1 = tree_hash(&s1).unwrap();
        let m2 = tree_hash(&s2).unwrap();
        let m3 = tree_hash(&s3).unwrap();
        let m4 = tree_hash(&s4).unwrap();

        assert_eq!(m1.digest, m2.digest);
        assert_ne!(m1.digest, m3.digest);
        assert_ne!(m1.digest, m4.digest);

        // Check variant name is preserved
        if let crate::merkle::Node::Enum(e) = &m1.node {
            assert_eq!(e.name, "Status");
            assert_eq!(e.variant, "Active");
        } else {
            panic!("Expected Enum node");
        }
    }

    #[test]
    fn test_vec_hash() {
        let v1: Vec<i32> = vec![1, 2, 3];
        let v2: Vec<i32> = vec![1, 2, 3];
        let v3: Vec<i32> = vec![1, 2, 4];

        let m1 = tree_hash(&v1).unwrap();
        let m2 = tree_hash(&v2).unwrap();
        let m3 = tree_hash(&v3).unwrap();

        assert_eq!(m1.digest, m2.digest);
        assert_ne!(m1.digest, m3.digest);
    }

    #[test]
    fn test_option_hash() {
        let o1: Option<i32> = Some(42);
        let o2: Option<i32> = Some(42);
        let o3: Option<i32> = None;

        let m1 = tree_hash(&o1).unwrap();
        let m2 = tree_hash(&o2).unwrap();
        let m3 = tree_hash(&o3).unwrap();

        assert_eq!(m1.digest, m2.digest);
        assert_ne!(m1.digest, m3.digest);
    }
}
