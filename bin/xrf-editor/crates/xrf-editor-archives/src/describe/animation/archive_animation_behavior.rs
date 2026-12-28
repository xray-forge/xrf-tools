use serde::Serialize;
use xray_animation_envelope::AnimationBehavior;

/// Behaviour of a channel outside its keys, `BEH_*` (`xrCore/Animation/Envelope.hpp`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ArchiveAnimationBehavior {
  /// `BEH_RESET`: zero.
  Reset,
  /// `BEH_CONSTANT`: holds the value of the nearest key, as every shipped channel does.
  Constant,
  /// `BEH_REPEAT`: plays the keyed range again from its start.
  Repeat,
  /// `BEH_OSCILLATE`: plays the keyed range forwards and back.
  Oscillate,
  /// `BEH_OFFSET`: repeats, with each pass starting where the last one ended.
  Offset,
  /// `BEH_LINEAR`: continues along the slope at the end key.
  Linear,
  /// Value without an engine name, kept as the stored number.
  Unnamed { value: u8 },
}

impl ArchiveAnimationBehavior {
  /// Returns the described behaviour of `behavior`.
  pub const fn of(behavior: AnimationBehavior) -> Self {
    match behavior {
      AnimationBehavior::Reset => Self::Reset,
      AnimationBehavior::Constant => Self::Constant,
      AnimationBehavior::Repeat => Self::Repeat,
      AnimationBehavior::Oscillate => Self::Oscillate,
      AnimationBehavior::Offset => Self::Offset,
      AnimationBehavior::Linear => Self::Linear,
      AnimationBehavior::Unknown(value) => Self::Unnamed { value },
    }
  }
}

#[cfg(test)]
mod tests {
  use xray_animation_envelope::AnimationBehavior;

  use super::ArchiveAnimationBehavior;

  #[test]
  fn each_behavior_is_the_one_the_envelope_declares() {
    assert_eq!(
      ArchiveAnimationBehavior::of(AnimationBehavior::Reset),
      ArchiveAnimationBehavior::Reset
    );
    assert_eq!(
      ArchiveAnimationBehavior::of(AnimationBehavior::Linear),
      ArchiveAnimationBehavior::Linear
    );
  }

  #[test]
  fn a_value_the_engine_does_not_name_keeps_its_number() {
    assert_eq!(
      ArchiveAnimationBehavior::of(AnimationBehavior::from(9)),
      ArchiveAnimationBehavior::Unnamed { value: 9 }
    );
  }
}
