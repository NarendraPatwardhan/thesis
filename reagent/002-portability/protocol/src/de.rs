use crate::{Error, Result};
use serde::de::{self, Deserialize};
use std::cell::RefCell;

pub struct BytesDeserializer<'de> {
    buffer: &'de [u8],
    position: RefCell<usize>,
}

impl<'de> BytesDeserializer<'de> {
    pub fn new() -> Self {
        BytesDeserializer {
            buffer: &[],
            position: RefCell::new(0),
        }
    }

    pub fn from_bytes<T>(&self, bytes: &'de [u8]) -> Result<T>
    where
        T: Deserialize<'de>,
    {
        let de = BytesDeserializer {
            buffer: bytes,
            position: RefCell::new(0),
        };
        T::deserialize(&de)
    }

    fn read_bytes(&self, len: usize) -> Result<Vec<u8>> {
        let mut pos = self.position.borrow_mut();
        let end = *pos + len;
        if end > self.buffer.len() {
            return Err(Error::Custom("Unexpected end of input".to_string()));
        }
        let result = self.buffer[*pos..end].to_vec();
        *pos = end;
        Ok(result)
    }

    fn read_u8(&self) -> Result<u8> {
        let bytes = self.read_bytes(1)?;
        Ok(bytes[0])
    }

    fn read_u32(&self) -> Result<u32> {
        let bytes = self.read_bytes(4)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn peek_position(&self) -> usize {
        *self.position.borrow()
    }
}

impl Default for BytesDeserializer<'_> {
    fn default() -> Self {
        Self::new()
    }
}

pub fn from_bytes<'a, T>(bytes: &'a [u8]) -> Result<T>
where
    T: de::Deserialize<'a>,
{
    let de = BytesDeserializer::default();
    de.from_bytes(bytes)
}

impl<'de> de::Deserializer<'de> for &BytesDeserializer<'de> {
    type Error = Error;

    fn deserialize_any<V: de::Visitor<'de>>(self, _visitor: V) -> Result<V::Value> {
        Err(Error::Unimplemented)
    }

    fn deserialize_bool<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        visitor.visit_bool(self.read_u8()? != 0)
    }

    fn deserialize_i8<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        visitor.visit_i8(self.read_u8()? as i8)
    }

    fn deserialize_i16<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        let bytes = self.read_bytes(2)?;
        visitor.visit_i16(i16::from_le_bytes([bytes[0], bytes[1]]))
    }

    fn deserialize_i32<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        visitor.visit_i32(self.read_u32()? as i32)
    }

    fn deserialize_i64<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        let bytes = self.read_bytes(8)?;
        visitor.visit_i64(i64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]))
    }

    fn deserialize_u8<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        visitor.visit_u8(self.read_u8()?)
    }

    fn deserialize_u16<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        let bytes = self.read_bytes(2)?;
        visitor.visit_u16(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    fn deserialize_u32<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        visitor.visit_u32(self.read_u32()?)
    }

    fn deserialize_u64<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        let bytes = self.read_bytes(8)?;
        visitor.visit_u64(u64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]))
    }

    fn deserialize_f32<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        let bytes = self.read_bytes(4)?;
        visitor.visit_f32(f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn deserialize_f64<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        let bytes = self.read_bytes(8)?;
        visitor.visit_f64(f64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]))
    }

    fn deserialize_char<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        let value = self.read_u32()?;
        visitor.visit_char(std::char::from_u32(value).ok_or(Error::InvalidData)?)
    }

    fn deserialize_str<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        let len = self.read_u32()? as usize;
        let start = self.peek_position();
        let end = start + len;
        if end > self.buffer.len() {
            return Err(Error::InvalidData);
        }
        let s = std::str::from_utf8(&self.buffer[start..end]).map_err(|_| Error::InvalidData)?;
        *self.position.borrow_mut() = end;
        visitor.visit_borrowed_str(s)
    }

    fn deserialize_string<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        let len = self.read_u32()? as usize;
        let bytes = self.read_bytes(len)?;
        let s = String::from_utf8(bytes).map_err(|_| Error::InvalidData)?;
        visitor.visit_string(s)
    }

    fn deserialize_bytes<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        let len = self.read_u32()? as usize;
        let start = self.peek_position();
        let end = start + len;
        if end > self.buffer.len() {
            return Err(Error::InvalidData);
        }
        let bytes = &self.buffer[start..end];
        *self.position.borrow_mut() = end;
        visitor.visit_borrowed_bytes(bytes)
    }

    fn deserialize_byte_buf<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        let len = self.read_u32()? as usize;
        let bytes = self.read_bytes(len)?;
        visitor.visit_byte_buf(bytes)
    }

    fn deserialize_option<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        let _remaining = self.read_u32()? as usize;
        let variant_index = self.read_u8()?;
        match variant_index {
            0 => de::Visitor::visit_none(visitor),
            1 => de::Visitor::visit_some(visitor, self),
            _ => Err(Error::InvalidData),
        }
    }

    fn deserialize_unit<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        match self.read_u8()? {
            0 => visitor.visit_unit(),
            _ => Err(Error::InvalidData),
        }
    }

    fn deserialize_unit_struct<V: de::Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value> {
        self.deserialize_unit(visitor)
    }

    fn deserialize_newtype_struct<V: de::Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value> {
        let len = self.read_u32()? as usize;
        visitor.visit_seq(SeqAccess::new(self, len))
    }

    fn deserialize_seq<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        let len = self.read_u32()? as usize;
        visitor.visit_seq(SeqAccess::new(self, len))
    }

    fn deserialize_tuple<V: de::Visitor<'de>>(self, _len: usize, visitor: V) -> Result<V::Value> {
        self.deserialize_seq(visitor)
    }

    fn deserialize_tuple_struct<V: de::Visitor<'de>>(
        self,
        _name: &'static str,
        _len: usize,
        visitor: V,
    ) -> Result<V::Value> {
        self.deserialize_seq(visitor)
    }

    fn deserialize_map<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        let len = self.read_u32()? as usize;
        visitor.visit_map(MapAccess::new(self, len))
    }

    fn deserialize_struct<V: de::Visitor<'de>>(
        self,
        _name: &'static str,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value> {
        self.deserialize_seq(visitor)
    }

    fn deserialize_enum<V: de::Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value> {
        let remaining = self.read_u32()? as usize;
        let variant_index = self.read_u8()?;
        visitor.visit_enum(EnumAccess::new(self, variant_index, remaining))
    }

    fn deserialize_identifier<V: de::Visitor<'de>>(self, _visitor: V) -> Result<V::Value> {
        Err(Error::Unimplemented)
    }

    fn deserialize_ignored_any<V: de::Visitor<'de>>(self, _visitor: V) -> Result<V::Value> {
        Err(Error::Unimplemented)
    }
}

struct SeqAccess<'a, 'de> {
    de: &'a BytesDeserializer<'de>,
    remaining: usize,
}

impl<'a, 'de> SeqAccess<'a, 'de> {
    fn new(de: &'a BytesDeserializer<'de>, remaining: usize) -> Self {
        SeqAccess { de, remaining }
    }
}

impl<'de> de::SeqAccess<'de> for SeqAccess<'_, 'de> {
    type Error = Error;

    fn next_element_seed<T>(&mut self, seed: T) -> Result<Option<T::Value>>
    where
        T: de::DeserializeSeed<'de>,
    {
        if self.remaining == 0 {
            return Ok(None);
        }

        let before = self.de.peek_position();
        let val = seed.deserialize(self.de)?;
        let consumed = self.de.peek_position() - before;

        self.remaining -= consumed;
        Ok(Some(val))
    }
}

struct MapAccess<'a, 'de> {
    de: &'a BytesDeserializer<'de>,
    remaining: usize,
}

impl<'a, 'de> MapAccess<'a, 'de> {
    fn new(de: &'a BytesDeserializer<'de>, len: usize) -> Self {
        MapAccess { de, remaining: len }
    }
}

impl<'de> de::MapAccess<'de> for MapAccess<'_, 'de> {
    type Error = Error;

    fn next_key_seed<K>(&mut self, seed: K) -> Result<Option<K::Value>>
    where
        K: de::DeserializeSeed<'de>,
    {
        if self.remaining == 0 {
            return Ok(None);
        }

        let before = self.de.peek_position();
        let val = seed.deserialize(self.de)?;
        let consumed = self.de.peek_position() - before;

        self.remaining -= consumed;
        Ok(Some(val))
    }

    fn next_value_seed<V>(&mut self, seed: V) -> Result<V::Value>
    where
        V: de::DeserializeSeed<'de>,
    {
        let before = self.de.peek_position();
        let val = seed.deserialize(self.de)?;
        let consumed = self.de.peek_position() - before;

        self.remaining -= consumed;
        Ok(val)
    }
}

struct EnumAccess<'a, 'de> {
    de: &'a BytesDeserializer<'de>,
    variant_index: u8,
    remaining: RefCell<usize>,
}

impl<'a, 'de> EnumAccess<'a, 'de> {
    fn new(de: &'a BytesDeserializer<'de>, variant_index: u8, remaining: usize) -> Self {
        EnumAccess {
            de,
            variant_index,
            remaining: RefCell::new(remaining),
        }
    }
}

impl<'de> de::EnumAccess<'de> for EnumAccess<'_, 'de> {
    type Error = Error;
    type Variant = Self;

    fn variant_seed<V>(self, seed: V) -> Result<(V::Value, Self::Variant)>
    where
        V: de::DeserializeSeed<'de>,
    {
        let val = seed.deserialize(de::value::U8Deserializer::<Error>::new(self.variant_index))?;
        Ok((val, self))
    }
}

impl<'de> de::VariantAccess<'de> for EnumAccess<'_, 'de> {
    type Error = Error;

    fn unit_variant(self) -> Result<()> {
        Ok(())
    }

    fn newtype_variant_seed<T>(self, seed: T) -> Result<T::Value>
    where
        T: de::DeserializeSeed<'de>,
    {
        seed.deserialize(self.de)
    }

    fn tuple_variant<V>(self, _len: usize, visitor: V) -> Result<V::Value>
    where
        V: de::Visitor<'de>,
    {
        let len = *self.remaining.borrow();
        visitor.visit_seq(SeqAccess::new(self.de, len))
    }

    fn struct_variant<V>(self, _fields: &'static [&'static str], visitor: V) -> Result<V::Value>
    where
        V: de::Visitor<'de>,
    {
        let len = *self.remaining.borrow();
        visitor.visit_seq(SeqAccess::new(self.de, len))
    }
}
