use std::fmt;

use serde::de::{self, DeserializeOwned, Deserializer, Visitor};
use serde::forward_to_deserialize_any;

/// Reader of the variant names a unit enum's `Deserialize` accepts, with serde's renames applied.
pub(crate) struct SerdeVariants;

impl SerdeVariants {
  /// Lists the names serde reads `T` by, empty when `T` is not an enum.
  pub(crate) fn list<T: DeserializeOwned>() -> &'static [&'static str] {
    let mut values: &'static [&'static str] = &[];
    let _read: Result<T, VariantsNoted> = T::deserialize(VariantProbe { values: &mut values });

    values
  }
}

/// Deserializer that reads no value and stores the variant names an enum requests.
struct VariantProbe<'a> {
  values: &'a mut &'static [&'static str],
}

impl<'de> Deserializer<'de> for VariantProbe<'_> {
  type Error = VariantsNoted;

  fn deserialize_any<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
    Err(VariantsNoted)
  }

  fn deserialize_enum<V: Visitor<'de>>(
    self,
    _name: &'static str,
    variants: &'static [&'static str],
    _visitor: V,
  ) -> Result<V::Value, Self::Error> {
    *self.values = variants;

    Err(VariantsNoted)
  }

  forward_to_deserialize_any! {
    bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option unit unit_struct
    newtype_struct seq tuple tuple_struct map struct identifier ignored_any
  }
}

/// Error that ends every [`VariantProbe`] read.
#[derive(Debug)]
struct VariantsNoted;

impl fmt::Display for VariantsNoted {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str("the variants are noted; no value is read")
  }
}

impl std::error::Error for VariantsNoted {}

impl de::Error for VariantsNoted {
  fn custom<T: fmt::Display>(_message: T) -> Self {
    Self
  }
}
