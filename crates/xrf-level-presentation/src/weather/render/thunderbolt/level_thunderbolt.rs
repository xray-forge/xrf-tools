use crate::weather::render::LevelThunderboltGradient;

/// `thunderbolts.ltx` section as `SThunderboltDesc` loads it.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelThunderbolt {
  pub name: String,
  /// `lightning_model` index among bolt models; `None` when unreadable.
  pub model: Option<u32>,
  /// `color_anim` index among bolt animators; `None` when `lanims.xr` lacks it.
  pub color: Option<u32>,
  pub top: LevelThunderboltGradient,
  pub center: LevelThunderboltGradient,
}
