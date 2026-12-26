use serde::{Deserialize, Serialize};

/// Options of the level object helpers a view draws.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderHelperOptions {
  /// Whether helpers are drawn at all.
  pub is_shown: bool,
  /// Kinds that are drawn, one bit each, as numbered by `RenderHelperObject::kind`.
  pub kinds: u32,
  /// Ids of the hidden objects, ascending.
  pub hidden: Vec<u32>,
  /// Ids of the selected objects, ascending; they never fade.
  pub selected: Vec<u32>,
  /// Id of the object under the pointer, which is highlighted and never fades.
  pub hovered: Option<u32>,
  /// Visibility of wires hidden behind the scene, from 0 to 1.
  pub occluded_strength: f32,
  /// Multiplier of every kind's draw distance.
  pub distance_scale: f32,
  /// Whether everything except marked models and the selection is dimmed and greyed ("Fade the rest").
  pub is_rest_faded: bool,
}

impl Default for RenderHelperOptions {
  fn default() -> Self {
    Self {
      is_shown: false,
      kinds: 0,
      hidden: Vec::new(),
      selected: Vec::new(),
      hovered: None,
      occluded_strength: 0.25,
      distance_scale: 1.0,
      is_rest_faded: false,
    }
  }
}
