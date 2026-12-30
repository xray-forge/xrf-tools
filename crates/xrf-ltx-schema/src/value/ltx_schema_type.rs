use std::fmt::{self, Display, Formatter};

use crate::value::ltx_schema_bounds::LtxSchemaBounds;
use crate::value::ltx_schema_scalar::LtxSchemaScalar;
use crate::value::ltx_schema_tuple_item::LtxSchemaTupleItem;

/// Type of a field's value, or of a value inside it.
#[derive(Clone, Debug, PartialEq)]
pub enum LtxSchemaType {
  Scalar {
    scalar: LtxSchemaScalar,
    bounds: LtxSchemaBounds,
    /// Unit of the number, for people alone: a number in the wrong unit is not detected.
    unit: Option<String>,
  },
  /// One of these words.
  Enum(Vec<String>),
  /// Value of any of these types.
  AnyOf(Vec<Self>),
  /// Name of something that the schema of this name governs.
  Reference(String),
  /// Fields, or the one value, of the schema of this name.
  Schema(String),
  /// List of values on one line, or of numbered records.
  List {
    items: Box<Self>,
    min_items: Option<usize>,
    max_items: Option<usize>,
  },
  /// Exactly these values, in order.
  Tuple(Vec<LtxSchemaTupleItem>),
  /// Values or parts, each under a name of its own.
  Map {
    /// Type of the names, `None` for any name.
    keys: Option<Box<Self>>,
    values: Box<Self>,
  },
}

impl LtxSchemaType {
  /// Type that takes any value.
  pub const ANY: Self = Self::scalar(LtxSchemaScalar::Any);

  /// Creates a scalar with neither bounds nor a unit.
  pub const fn scalar(scalar: LtxSchemaScalar) -> Self {
    Self::Scalar {
      scalar,
      bounds: LtxSchemaBounds::UNBOUNDED,
      unit: None,
    }
  }

  /// Returns the name that says all of the type, `None` when it takes a record.
  pub(crate) fn find_name(&self) -> Option<String> {
    match self {
      Self::Scalar {
        scalar,
        bounds,
        unit: None,
      } if *bounds == LtxSchemaBounds::UNBOUNDED => Some(String::from(scalar.as_name())),
      Self::Schema(name) => Some(format!("${name}")),
      _ => None,
    }
  }

  /// Returns the types directly inside this one.
  pub(crate) fn list_inner(&self) -> Vec<&Self> {
    match self {
      Self::Scalar { .. } | Self::Enum(_) | Self::Reference(_) | Self::Schema(_) => Vec::new(),
      Self::AnyOf(types) => types.iter().collect(),
      Self::List { items, .. } => vec![items],
      Self::Tuple(items) => items.iter().map(|item| &item.value).collect(),
      Self::Map { keys, values } => keys.iter().chain([values]).map(|inner| &**inner).collect(),
    }
  }
}

impl Display for LtxSchemaType {
  /// Writes the type for a person, as an issue names it: `f32 above 0 metres`.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Scalar { scalar, bounds, unit } => {
        formatter.write_str(scalar.as_name())?;

        if *bounds != LtxSchemaBounds::UNBOUNDED {
          write!(formatter, " {bounds}")?;
        }

        match unit {
          Some(unit) => write!(formatter, " {unit}"),
          None => Ok(()),
        }
      }
      Self::Enum(words) => formatter.write_str(&words.join(", ")),
      Self::AnyOf(types) => {
        let types: Vec<String> = types.iter().map(ToString::to_string).collect();

        formatter.write_str(&types.join("; "))
      }
      Self::Reference(schema) => write!(formatter, "the name of a ${schema}"),
      Self::Schema(schema) => write!(formatter, "${schema}"),
      Self::List { items, .. } => write!(formatter, "a list of {items}"),
      Self::Tuple(items) => {
        let items: Vec<String> = items.iter().map(|item| item.value.to_string()).collect();

        write!(formatter, "[{}]", items.join(", "))
      }
      Self::Map { values, .. } => write!(formatter, "a map of {values}"),
    }
  }
}
