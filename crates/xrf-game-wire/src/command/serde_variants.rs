use std::fmt;

use serde::de::{self, DeserializeOwned, Deserializer, Visitor};
use serde::forward_to_deserialize_any;

/// The variant names a unit enum's `Deserialize` reads it by, its renames applied, so a choice's values come from the
/// declaration serde already reads rather than a list beside it.
pub(crate) struct SerdeVariants;

impl SerdeVariants {
  /// The names serde reads `T` by; none for a type serde reads as no enum.
  pub(crate) fn list<T: DeserializeOwned>() -> &'static [&'static str] {
    let mut values: &'static [&'static str] = &[];
    let _read: Result<T, VariantsNoted> = T::deserialize(VariantProbe { values: &mut values });

    values
  }
}

/// A deserializer reading no value, which notes the variant names an enum asks it for.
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

/// How [`VariantProbe`] ends every read: it reads no value, once the names are noted or none were asked for.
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
