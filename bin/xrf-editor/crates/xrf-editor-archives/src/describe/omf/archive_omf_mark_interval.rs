use serde::Serialize;

/// One interval of a motion mark, in seconds from the start of the motion.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveOmfMarkInterval {
  pub from: f32,
  pub to: f32,
}
