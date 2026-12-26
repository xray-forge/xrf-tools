use serde::{Deserialize, Serialize};

/// Transient resource of a frame, as the frame graph placed it.
///
/// `ordinal` is the pooled texture or buffer of its kind that it shares, and `first` and `last` are the passes it lives
/// between.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderGraphTransient {
  pub label: String,
  pub is_texture: bool,
  pub ordinal: u32,
  pub first: u32,
  pub last: u32,
  pub bytes: u64,
}
