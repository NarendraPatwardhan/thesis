use crate::{Error, Result};
use serde::ser::{self, Serialize};
use std::cell::RefCell;

pub struct BytesSerializer {
    buffer: RefCell<Vec<u8>>,
    offsets: RefCell<Vec<usize>>,
}

impl BytesSerializer {
    pub fn new() -> Self {
        BytesSerializer {
            buffer: RefCell::new(Vec::new()),
            offsets: RefCell::new(Vec::new()),
        }
    }

    pub fn to_bytes<T: Serialize>(&self, value: &T) -> Result<Vec<u8>> {
        value.serialize(self)?;
        Ok(self.buffer.take())
    }

    fn start_bytelen_encoding(&self) -> Result<&Self> {
        self.offsets.borrow_mut().push(self.buffer.borrow().len());
        self.buffer.borrow_mut().extend(&0u32.to_le_bytes());
        Ok(self)
    }

    fn end_bytelen_encoding(&self) -> Result<()> {
        let buffer_len = self.buffer.borrow().len();
        let offset = self
            .offsets
            .borrow_mut()
            .pop()
            .ok_or(Error::UnresolvedPrefix)?;
        let len = (buffer_len - offset - 4) as u32;
        self.buffer.borrow_mut()[offset..offset + 4].copy_from_slice(&len.to_le_bytes());
        Ok(())
    }
}

impl Default for BytesSerializer {
    fn default() -> Self {
        Self::new()
    }
}

pub fn to_bytes<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    let ser = BytesSerializer::default();
    ser.to_bytes(value)
}

impl ser::Serializer for &BytesSerializer {
    type Ok = ();
    type Error = Error;

    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    fn serialize_bool(self, v: bool) -> Result<()> {
        self.serialize_u8(if v { 1 } else { 0 })
    }

    fn serialize_i8(self, v: i8) -> Result<()> {
        self.serialize_u8(v as u8)
    }

    fn serialize_i16(self, v: i16) -> Result<()> {
        self.buffer.borrow_mut().extend(&v.to_le_bytes());
        Ok(())
    }

    fn serialize_i32(self, v: i32) -> Result<()> {
        self.buffer.borrow_mut().extend(&v.to_le_bytes());
        Ok(())
    }

    fn serialize_i64(self, v: i64) -> Result<()> {
        self.buffer.borrow_mut().extend(&v.to_le_bytes());
        Ok(())
    }

    fn serialize_u8(self, v: u8) -> Result<()> {
        self.buffer.borrow_mut().push(v);
        Ok(())
    }

    fn serialize_u16(self, v: u16) -> Result<()> {
        self.buffer.borrow_mut().extend(&v.to_le_bytes());
        Ok(())
    }

    fn serialize_u32(self, v: u32) -> Result<()> {
        self.buffer.borrow_mut().extend(&v.to_le_bytes());
        Ok(())
    }

    fn serialize_u64(self, v: u64) -> Result<()> {
        self.buffer.borrow_mut().extend(&v.to_le_bytes());
        Ok(())
    }

    fn serialize_f32(self, v: f32) -> Result<()> {
        self.buffer.borrow_mut().extend(&v.to_le_bytes());
        Ok(())
    }

    fn serialize_f64(self, v: f64) -> Result<()> {
        self.buffer.borrow_mut().extend(&v.to_le_bytes());
        Ok(())
    }

    fn serialize_char(self, v: char) -> Result<()> {
        self.serialize_u32(v as u32)
    }

    fn serialize_str(self, v: &str) -> Result<()> {
        let vb = v.as_bytes();
        self.serialize_u32(vb.len() as u32)?;
        self.buffer.borrow_mut().extend(vb);
        Ok(())
    }

    fn serialize_bytes(self, v: &[u8]) -> Result<()> {
        self.serialize_u32(v.len() as u32)?;
        self.buffer.borrow_mut().extend(v);
        Ok(())
    }

    fn serialize_none(self) -> Result<()> {
        self.start_bytelen_encoding()?;
        self.serialize_u8(0)?;
        self.end_bytelen_encoding()
    }

    fn serialize_some<T>(self, v: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        self.start_bytelen_encoding()?;
        self.serialize_u8(1)?;
        v.serialize(self)?;
        self.end_bytelen_encoding()
    }

    fn serialize_unit(self) -> Result<()> {
        self.serialize_u8(0)
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<()> {
        self.serialize_unit()
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        variant_index: u32,
        _variant: &'static str,
    ) -> Result<()> {
        self.start_bytelen_encoding()?;
        if variant_index <= u8::MAX as u32 {
            self.serialize_u8(variant_index as u8)?;
            self.end_bytelen_encoding()?;
            Ok(())
        } else {
            Err(Error::MaxDiscriminant)
        }
    }

    fn serialize_newtype_struct<T>(self, _name: &'static str, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        self.start_bytelen_encoding()?;
        if value.serialize(self).is_ok() {
            self.end_bytelen_encoding()
        } else {
            Err(Error::InvalidData)
        }
    }

    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        variant_index: u32,
        _variant: &'static str,
        value: &T,
    ) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        self.start_bytelen_encoding()?;
        if variant_index <= u8::MAX as u32 {
            self.serialize_u8(variant_index as u8)?;
            value.serialize(self)?;
            self.end_bytelen_encoding()?;
            Ok(())
        } else {
            Err(Error::MaxDiscriminant)
        }
    }

    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq> {
        self.start_bytelen_encoding()
    }

    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple> {
        self.start_bytelen_encoding()
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct> {
        self.start_bytelen_encoding()
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant> {
        self.start_bytelen_encoding()?;
        if variant_index <= u8::MAX as u32 {
            self.serialize_u8(variant_index as u8)?;
            Ok(self)
        } else {
            Err(Error::MaxDiscriminant)
        }
    }

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap> {
        self.start_bytelen_encoding()
    }

    fn serialize_struct(self, _name: &'static str, _len: usize) -> Result<Self::SerializeStruct> {
        self.start_bytelen_encoding()
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant> {
        self.start_bytelen_encoding()?;
        if variant_index <= u8::MAX as u32 {
            self.serialize_u8(variant_index as u8)?;
            Ok(self)
        } else {
            Err(Error::MaxDiscriminant)
        }
    }
}

impl ser::SerializeSeq for &BytesSerializer {
    type Ok = ();
    type Error = Error;

    fn serialize_element<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(*self)
    }

    fn end(self) -> Result<()> {
        self.end_bytelen_encoding()
    }
}

impl ser::SerializeTuple for &BytesSerializer {
    type Ok = ();
    type Error = Error;

    fn serialize_element<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(*self)
    }

    fn end(self) -> Result<()> {
        self.end_bytelen_encoding()
    }
}

impl ser::SerializeTupleStruct for &BytesSerializer {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(*self)
    }

    fn end(self) -> Result<()> {
        self.end_bytelen_encoding()
    }
}

impl ser::SerializeTupleVariant for &BytesSerializer {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(*self)
    }

    fn end(self) -> Result<()> {
        self.end_bytelen_encoding()
    }
}

impl ser::SerializeMap for &BytesSerializer {
    type Ok = ();
    type Error = Error;

    fn serialize_key<T>(&mut self, key: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        key.serialize(*self)
    }

    fn serialize_value<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(*self)
    }

    fn end(self) -> Result<()> {
        self.end_bytelen_encoding()
    }
}

impl ser::SerializeStruct for &BytesSerializer {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T>(&mut self, _key: &'static str, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(*self)
    }

    fn end(self) -> Result<()> {
        self.end_bytelen_encoding()
    }
}

impl ser::SerializeStructVariant for &BytesSerializer {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T>(&mut self, _key: &'static str, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(*self)
    }

    fn end(self) -> Result<()> {
        self.end_bytelen_encoding()
    }
}
