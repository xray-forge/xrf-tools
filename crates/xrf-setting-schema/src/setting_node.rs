use serde::Serialize;
use xrf_collections::BTreeMap;

use crate::setting_field::SettingField;

/// Node of a settings description: one setting, or a group of nodes by serialized name.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum SettingNode {
  Field(SettingField),
  #[expect(
    clippy::use_self,
    reason = "Specta's derive copies the type where `Self` names another"
  )]
  Group(BTreeMap<String, SettingNode>),
}

impl SettingNode {
  /// Gives a field its explanation. A group stays unchanged, since its settings have their own.
  pub fn into_explained(self, about: &str) -> Self {
    match self {
      Self::Field(field) => Self::Field(SettingField {
        about: String::from(about),
        ..field
      }),
      Self::Group(group) => Self::Group(group),
    }
  }

  /// Marks a field as one that may be unset, where `none` tells the meaning of that. A group stays unchanged.
  pub fn into_optional(self, none: &str) -> Self {
    match self {
      Self::Field(field) => Self::Field(SettingField {
        none: Some(String::from(none)),
        ..field
      }),
      Self::Group(group) => Self::Group(group),
    }
  }

  /// Marks a field, or every field of a group, as a tunable.
  pub fn into_tuning(self) -> Self {
    match self {
      Self::Field(field) => Self::Field(SettingField {
        is_tuning: true,
        ..field
      }),
      Self::Group(group) => Self::Group(group.into_iter().map(|(key, node)| (key, node.into_tuning())).collect()),
    }
  }

  /// Finds the field at `keys`, the serialized names leading to it from this node; `None` when they name a group or
  /// nothing.
  pub fn find_field<'a>(&self, keys: impl IntoIterator<Item = &'a str>) -> Option<&SettingField> {
    let node: &Self = keys.into_iter().try_fold(self, |node, key| match node {
      Self::Group(group) => group.get(key),
      Self::Field(_) => None,
    })?;

    match node {
      Self::Field(field) => Some(field),
      Self::Group(_) => None,
    }
  }
}
