use serde::Serialize;
use xray_light_anim::LightAnimItem;

use crate::data::lights::light_animator_key::LightAnimatorKey;

/// Colour animation of `lanims.xr` (`CLAItem`), which replaces the colour of the lights it drives.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LightAnimatorDescription {
  pub fps: f32,
  pub frame_count: u32,
  /// Keys ordered by frame, one per frame; shipped libraries also have keys before frame zero.
  pub keys: Vec<LightAnimatorKey>,
}

impl LightAnimatorDescription {
  /// Describes an animation with the keys the engine holds after loading (`LightAnimItem::to_loaded_keys`).
  ///
  /// Colours are `RGB`, because `CHangingLamp` swaps the result of `CalculateBGR` back.
  pub fn of(item: &LightAnimItem, is_bgr: bool) -> Self {
    Self {
      fps: item.fps,
      frame_count: item.frame_count,
      keys: item
        .to_loaded_keys(is_bgr)
        .into_iter()
        .map(|key| LightAnimatorKey {
          frame: key.frame,
          color: [key.get_red(), key.get_green(), key.get_blue()].map(f32::from),
        })
        .collect(),
    }
  }
}
