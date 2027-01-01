use std::time::Duration;

use serde::Serialize;
use xray_light_anim::LightAnimItem;
use xrf_math::glam::Vec3;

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

  /// Returns the colour at `frame`, each channel in `[0, 255]`, as `CLAItem::InterpolateRGB` does.
  ///
  /// It blends linearly between two keys, holds the last key's colour past the end, and is black without keys.
  pub fn get_color(&self, frame: f32) -> Vec3 {
    let keys: &[LightAnimatorKey] = &self.keys;
    let next: Option<usize> = keys.iter().position(|key| key.frame as f32 > frame);

    match (next, keys.first(), keys.last()) {
      (_, None, _) | (_, _, None) => Vec3::ZERO,
      // `None` is past the last key; `Some(0)` has no key before it to blend from.
      (None, _, Some(last)) => Vec3::from(last.color),
      (Some(0), Some(first), _) => Vec3::from(first.color),
      (Some(next), _, _) => {
        let (from, to) = (&keys[next - 1], &keys[next]);
        let blend: f32 = (frame - from.frame as f32) / (to.frame as f32 - from.frame as f32);

        Vec3::from(from.color).lerp(Vec3::from(to.color), blend)
      }
    }
  }

  /// Returns the colour at `time` of the animation played over and over, each channel in `[0, 255]`, as
  /// `CLAItem::CalculateRGB` does.
  pub fn get_color_at(&self, time: Duration) -> Vec3 {
    let length: f64 = f64::from(self.frame_count) / f64::from(self.fps);
    let played: f32 = if length > 0.0 && length.is_finite() {
      (time.as_secs_f64() % length) as f32
    } else {
      0.0
    };

    self.get_color((played * self.fps).floor())
  }
}
