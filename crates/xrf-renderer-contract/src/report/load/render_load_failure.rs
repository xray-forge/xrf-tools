use serde::Serialize;

/// Part of a level that could not be read, with the reason; `name` is a sector's index or a visual's name.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderLoadFailure {
  pub name: String,
  pub reason: String,
}
