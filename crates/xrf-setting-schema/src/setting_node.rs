use std::collections::BTreeMap;

use serde::Serialize;

use crate::setting_field::SettingField;

/// One node of the settings' description: a setting's field, or a group of nodes by each one's serialized name.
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
  /// This node as an `Option` of its type describes it: a field that may be unset, none meaning `none`. A group stays
  /// as it is, as no editor offers a whole group unset.
  pub fn into_optional(self, none: &str) -> Self {
    match self {
      Self::Field(field) => Self::Field(SettingField {
        none: Some(String::from(none)),
        ..field
      }),
      Self::Group(group) => Self::Group(group),
    }
  }

  /// This node marked a tunable, every field of a group with it.
  pub fn into_tuning(self) -> Self {
    match self {
      Self::Field(field) => Self::Field(SettingField {
        is_tuning: true,
        ..field
      }),
      Self::Group(group) => Self::Group(group.into_iter().map(|(key, node)| (key, node.into_tuning())).collect()),
    }
  }

  /// Returns the field at `keys`, each a group's serialized name from this node down; `None` when they name a group or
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
