use serde::Serialize;
use xray_skeleton::SkeletonMotionDefinition;

/// Blending of a motion in and out, in the values the engine uses.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveOmfBlend {
  /// Blend-in value of the engine, `1.5 × Dequantize(accrue)`.
  pub accrue: f32,
  /// Blend-out value of the engine, after it replaces the declared one if needed.
  pub falloff: f32,
  pub declared_accrue: f32,
  pub declared_falloff: f32,
  /// Whether the engine replaces the declared falloff.
  pub is_falloff_replaced: bool,
}

impl ArchiveOmfBlend {
  /// Computes the blend of a definition as `CMotionDef::Load` does (`xrCore/Animation/SkeletonMotions.cpp`).
  pub fn of(definition: &SkeletonMotionDefinition) -> Self {
    Self {
      accrue: definition.get_engine_accrue(),
      falloff: definition.get_engine_falloff(),
      declared_accrue: definition.accrue,
      declared_falloff: definition.falloff,
      is_falloff_replaced: definition.is_falloff_replaced(),
    }
  }
}

#[cfg(test)]
mod tests {
  use xray_skeleton::{SkeletonMotionDefinition, SkeletonMotionFlag};

  use super::ArchiveOmfBlend;

  fn assert_near(value: f32, expected: f32) {
    assert!((value - expected).abs() < 0.01, "{value} is not near {expected}");
  }

  fn blend(accrue: f32, falloff: f32, is_fx: bool) -> ArchiveOmfBlend {
    ArchiveOmfBlend::of(&SkeletonMotionDefinition {
      name: String::from("idle"),
      flags: if is_fx { SkeletonMotionFlag::Fx.mask() } else { 0 },
      bone_or_part: 0,
      motion: 0,
      speed: 1.0,
      power: 1.0,
      accrue,
      falloff,
      marks: Vec::new(),
    })
  }

  #[test]
  fn the_engine_blends_over_half_again_what_the_file_declares() {
    // The most common pair in vanilla by far: accrue and falloff both 2.
    let blend: ArchiveOmfBlend = blend(2.0, 2.0, false);

    assert_near(blend.accrue, 3.0);
    assert_near(blend.falloff, 3.0);
    assert_eq!(blend.declared_accrue, 2.0);
  }

  #[test]
  fn a_cycle_declaring_a_falloff_at_or_above_its_accrue_has_it_replaced() {
    let blend: ArchiveOmfBlend = blend(2.0, 5.0, false);

    assert!(blend.is_falloff_replaced);
    assert_eq!(blend.declared_falloff, 5.0);
    assert!(blend.falloff < blend.accrue, "the replacement puts it one step under");
  }

  #[test]
  fn an_effect_keeps_the_falloff_it_declares() {
    let blend: ArchiveOmfBlend = blend(2.0, 5.0, true);

    assert!(!blend.is_falloff_replaced);
    assert_near(blend.falloff, 7.5);
  }

  #[test]
  fn a_cycle_declaring_no_accrue_blends_out_over_the_quantizers_ceiling() {
    // True of 417 motions in the checked trees, all of them cycles: `u16(0 - 1)` is 65535, not 0.
    let blend: ArchiveOmfBlend = blend(0.0, 0.0, false);

    assert!(blend.is_falloff_replaced);
    assert_eq!(blend.accrue, 0.0);
    assert_near(blend.falloff, 150.0);
  }

  #[test]
  fn an_effect_declaring_no_accrue_is_left_alone() {
    let blend: ArchiveOmfBlend = blend(0.0, 0.0, true);

    assert_eq!((blend.accrue, blend.falloff), (0.0, 0.0));
  }
}
