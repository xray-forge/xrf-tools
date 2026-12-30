use std::ops::Bound;

use xrf_ltx::LtxValue;
use xrf_ltx_schema::{
  LtxSchemaBounds, LtxSchemaField, LtxSchemaPresence, LtxSchemaScalar, LtxSchemaTupleItem, LtxSchemaType,
};

/// Creates the fields and the types of the schemas.
pub(crate) struct SchemaField;

impl SchemaField {
  pub(crate) const TEXT: LtxSchemaType = LtxSchemaType::scalar(LtxSchemaScalar::String);
  pub(crate) const SWITCH: LtxSchemaType = LtxSchemaType::scalar(LtxSchemaScalar::Bool);
  /// Bounds of a number that is zero or more.
  pub(crate) const FROM_ZERO: LtxSchemaBounds = LtxSchemaBounds {
    min: Bound::Included(0.0),
    max: Bound::Unbounded,
  };
  /// Bounds of a number that is more than zero.
  pub(crate) const ABOVE_ZERO: LtxSchemaBounds = LtxSchemaBounds {
    min: Bound::Excluded(0.0),
    max: Bound::Unbounded,
  };
  /// Bounds of a part of a whole.
  pub(crate) const FRACTION: LtxSchemaBounds = LtxSchemaBounds {
    min: Bound::Included(0.0),
    max: Bound::Included(1.0),
  };

  /// Creates a field that must be written.
  pub(crate) fn required(value: LtxSchemaType) -> LtxSchemaField {
    LtxSchemaField::new(value, LtxSchemaPresence::Required)
  }

  /// Creates a field that has no value when it is left out.
  pub(crate) fn optional(value: LtxSchemaType) -> LtxSchemaField {
    LtxSchemaField::new(value, LtxSchemaPresence::Optional)
  }

  /// Creates a field that has the value `default` when it is left out.
  pub(crate) fn defaulted(value: LtxSchemaType, default: &str) -> LtxSchemaField {
    LtxSchemaField::new(value, LtxSchemaPresence::Default(LtxValue::Text(String::from(default))))
  }

  /// Creates the type of a number, with its unit when it has one.
  pub(crate) fn number(bounds: LtxSchemaBounds, unit: Option<&str>) -> LtxSchemaType {
    LtxSchemaType::Scalar {
      scalar: LtxSchemaScalar::F32,
      bounds,
      unit: unit.map(String::from),
    }
  }

  /// Creates the type of two numbers, the least and the greatest.
  pub(crate) fn range() -> LtxSchemaType {
    LtxSchemaType::Tuple(vec![
      LtxSchemaTupleItem {
        value: LtxSchemaType::scalar(LtxSchemaScalar::F32),
        is_optional: false,
      };
      2
    ])
  }

  /// Creates the type of a list of at least `least` items.
  pub(crate) fn list(items: LtxSchemaType, least: Option<usize>) -> LtxSchemaType {
    LtxSchemaType::List {
      items: Box::new(items),
      min_items: least,
      max_items: None,
    }
  }

  /// Creates the type of values that each have a name.
  pub(crate) fn map(values: LtxSchemaType) -> LtxSchemaType {
    LtxSchemaType::Map {
      keys: None,
      values: Box::new(values),
    }
  }

  /// Creates the type of a part that the schema `name` describes.
  pub(crate) fn part(name: &str) -> LtxSchemaType {
    LtxSchemaType::Schema(String::from(name))
  }

  /// Creates the type of the name of a definition of `kind`.
  pub(crate) fn reference(kind: &str) -> LtxSchemaType {
    LtxSchemaType::Reference(String::from(kind))
  }
}
