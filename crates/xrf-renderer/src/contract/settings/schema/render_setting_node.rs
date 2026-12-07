use std::collections::BTreeMap;

use serde::Serialize;

use crate::contract::settings::schema::render_setting_field::RenderSettingField;

/// One node of the settings' description: a setting's field, or a group of nodes by each one's serialized name.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum RenderSettingNode {
  Field(RenderSettingField),
  #[expect(
    clippy::use_self,
    reason = "Specta's derive copies the type where `Self` names another"
  )]
  Group(BTreeMap<String, RenderSettingNode>),
}

impl RenderSettingNode {
  /// Returns the field at `keys`, each a group's serialized name from this node down; `None` when they name a group or
  /// nothing.
  pub fn find_field<'a>(&self, keys: impl IntoIterator<Item = &'a str>) -> Option<&RenderSettingField> {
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
