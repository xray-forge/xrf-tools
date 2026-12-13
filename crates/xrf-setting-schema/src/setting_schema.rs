use crate::setting_field::SettingField;
use crate::setting_kind::SettingKind;
use crate::setting_node::SettingNode;

/// A type whose values are settings, described for whatever edits them (the editor's page, the game's panel and
/// console): a group of settings, a choice, or a flag. Derived (`#[derive(SettingSchema)]`) where each field's bounds
/// stand beside it; a number is described by the bounds on its field, never by its type.
pub trait SettingSchema {
  fn describe() -> SettingNode;

  /// Hold every setting to the bounds [`Self::describe`] gives it, as an editor of them holds what it stores, so a
  /// value sent from elsewhere is used as that editor would show it. A flag or a choice is held by its type already,
  /// and what the settings do not set is left as it is.
  fn hold_to_bounds(&mut self) {}
}

impl SettingSchema for bool {
  fn describe() -> SettingNode {
    SettingNode::Field(SettingField::from(SettingKind::Flag))
  }
}
