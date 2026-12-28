use serde::Serialize;
use xray_light_anim::LightAnimItem;

/// One colour animation.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLightAnimItem {
  /// Name that lights, glows and particle effects refer to the animation by.
  pub name: String,
  pub fps: f32,
  pub frames: u32,
  /// Duration in seconds, absent for an animation whose frame rate is not positive.
  pub duration_seconds: Option<f32>,
  pub keys: usize,
}

impl ArchiveLightAnimItem {
  /// Describes every animation of a library, in file order.
  pub fn of_all(items: &[LightAnimItem]) -> Vec<Self> {
    items.iter().map(Self::of).collect()
  }

  /// Describes one animation.
  fn of(item: &LightAnimItem) -> Self {
    Self {
      name: item.name.clone(),
      fps: item.fps,
      frames: item.frame_count,
      duration_seconds: item.get_duration_seconds(),
      keys: item.keys.len(),
    }
  }
}
