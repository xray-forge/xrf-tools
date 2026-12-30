use std::borrow::Cow;

use crate::attribute::attribute_base::AttributeBase;
use crate::attribute::attribute_range::AttributeRange;

/// Definition of an attribute: its name for saves, scripts and data, the source of its base, and the range of its
/// current value.
#[derive(Clone, Debug, PartialEq)]
pub struct AttributeDefinition {
  pub name: Cow<'static, str>,
  /// Description for a person.
  pub help: &'static str,
  pub base: AttributeBase,
  pub range: AttributeRange,
}

impl AttributeDefinition {
  /// Creates an attribute that the creature's row keeps, starting at `default`.
  pub const fn stored(name: &'static str, help: &'static str, default: f32, range: AttributeRange) -> Self {
    Self {
      name: Cow::Borrowed(name),
      help,
      base: AttributeBase::Stored { default },
      range,
    }
  }

  /// Creates an attribute whose base comes from the config of its reader.
  pub const fn configured(name: &'static str, help: &'static str, range: AttributeRange) -> Self {
    Self {
      name: Cow::Borrowed(name),
      help,
      base: AttributeBase::Configured,
      range,
    }
  }

  /// Creates an attribute that another system keeps.
  pub const fn owned(name: &'static str, help: &'static str) -> Self {
    Self {
      name: Cow::Borrowed(name),
      help,
      base: AttributeBase::Owned,
      range: AttributeRange::ANY,
    }
  }

  /// Returns whether the creature's row keeps the attribute.
  pub const fn is_stored(&self) -> bool {
    matches!(self.base, AttributeBase::Stored { .. })
  }
}
