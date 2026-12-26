use serde::Serialize;

use crate::declaration::LtxDeclarationStatement;

/// Statement that writes a section or a field, as authored; a later patch can still override or delete it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxDeclaration {
  /// Engine identity of the config holding the statement.
  pub path: String,
  /// The mount that supplied that config, as the inventory names it.
  pub source: String,
  /// Whether a loose file backs that config.
  pub is_physical: bool,
  /// One-based line the statement was written on.
  pub line: u32,
  /// Section header above the statement, or the statement itself; absent for a key before the first header.
  pub section: Option<String>,
  /// That header's operation prefix: empty, `!`, `@` or `!!`.
  pub section_operation: String,
  /// Whether a prefix on the statement or its header makes it a DLTX patch, which standard LTX refuses.
  pub is_patch: bool,
  #[serde(flatten)]
  pub statement: LtxDeclarationStatement,
}
