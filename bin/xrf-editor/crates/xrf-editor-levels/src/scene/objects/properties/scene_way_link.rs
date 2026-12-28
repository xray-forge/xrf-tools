use serde::Serialize;
use xray_editable_level::EditableWayLink;

/// Link from one point of a way to another.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SceneWayLink {
  /// Index of the target in the way's points.
  pub to: u32,
  pub probability: f32,
}

impl From<&EditableWayLink> for SceneWayLink {
  fn from(link: &EditableWayLink) -> Self {
    Self {
      to: link.to as u32,
      probability: link.probability,
    }
  }
}
