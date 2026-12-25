use std::borrow::Cow;

use crate::attribute::attribute_base::AttributeBase;
use crate::attribute::attribute_range::AttributeRange;

/// What an attribute is: the name saves, scripts and data know it by, where its base comes from and the range its
/// current value is held to.
#[derive(Clone, Debug, PartialEq)]
pub struct AttributeDefinition {
  pub name: Cow<'static, str>,
  /// What it is, for a person.
  pub help: &'static str,
  pub base: AttributeBase,
  pub range: AttributeRange,
}

impl AttributeDefinition {
  /// An attribute the creature's row keeps, starting at `default`.
  pub const fn stored(name: &'static str, help: &'static str, default: f32, range: AttributeRange) -> Self {
    Self {
      name: Cow::Borrowed(name),
      help,
      base: AttributeBase::Stored { default },
      range,
    }
  }

  /// An attribute whose base its reader's config gives.
  pub const fn configured(name: &'static str, help: &'static str, range: AttributeRange) -> Self {
    Self {
      name: Cow::Borrowed(name),
      help,
      base: AttributeBase::Configured,
      range,
    }
  }

  /// An attribute another system keeps.
  pub const fn owned(name: &'static str, help: &'static str) -> Self {
    Self {
      name: Cow::Borrowed(name),
      help,
      base: AttributeBase::Owned,
      range: AttributeRange::ANY,
    }
  }
}
