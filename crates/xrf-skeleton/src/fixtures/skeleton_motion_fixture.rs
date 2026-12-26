use crate::{
  SkeletonMotion, SkeletonMotionBank, SkeletonMotionDefinition, SkeletonMotionPayload, SkeletonPart, SkeletonPartBone,
};

/// Generated motions of a skeleton, with varying keys.
///
/// Key runs are mixed as in the shipped banks: of 20 bones, nine stream rotations over a held offset, nine hold both,
/// one streams 8-bit translations and one 16-bit ones.
#[derive(Clone, Copy)]
pub struct SkeletonMotionFixture {
  pub bones: usize,
  pub frames: u32,
}

impl SkeletonMotionFixture {
  /// A stalker's 45 bones over 80 frames, close to the shipped banks' mean of 77.
  pub const STALKER: Self = Self { bones: 45, frames: 80 };

  /// Flags of a key run, as `SkeletonMotions.hpp` names them.
  const TRANSLATION_KEYS_PRESENT: u8 = 1 << 0;
  const ROTATION_KEYS_ABSENT: u8 = 1 << 1;
  const TRANSLATION_KEYS_16_BIT: u8 = 1 << 2;

  /// Returns the name of the bone numbered `bone`.
  pub fn render_bone_name(bone: usize) -> String {
    format!("bip01_bone_{bone:02}")
  }

  /// Creates one motion of every bone, labelled `label`.
  pub fn render_payload(&self, label: &str) -> SkeletonMotionPayload {
    let mut keys: Vec<u8> = Vec::new();

    for bone in 0..self.bones {
      self.render_run(bone, &mut keys);
    }

    SkeletonMotionPayload {
      label: String::from(label),
      count: self.frames,
      keys,
    }
  }

  /// Creates a bank with one motion per name, all with the same keys, and one partition of every bone.
  pub fn render_bank(&self, names: impl IntoIterator<Item = String>) -> SkeletonMotionBank {
    let payload: SkeletonMotionPayload = self.render_payload("");

    SkeletonMotionBank {
      version: SkeletonMotionBank::MAXIMUM_VERSION,
      parts: vec![SkeletonPart {
        name: String::from("default"),
        bones: (0..self.bones)
          .map(|bone| SkeletonPartBone {
            name: Self::render_bone_name(bone),
            run: bone as u32,
          })
          .collect(),
      }],
      motions: (0..)
        .zip(names)
        .map(|(index, name)| SkeletonMotion {
          definition: SkeletonMotionDefinition {
            name: name.clone(),
            flags: 0,
            bone_or_part: 0,
            motion: index,
            speed: 1.0,
            power: 1.0,
            accrue: 2.0,
            falloff: 2.0,
            marks: Vec::new(),
          },
          payload: SkeletonMotionPayload {
            label: name,
            ..payload.clone()
          },
        })
        .collect(),
    }
  }

  /// Appends the keys of one bone's run.
  fn render_run(&self, bone: usize, keys: &mut Vec<u8>) {
    let flags: u8 = match bone % 20 {
      0..9 => 0,
      9..18 => Self::ROTATION_KEYS_ABSENT,
      18 => Self::TRANSLATION_KEYS_PRESENT,
      _ => Self::TRANSLATION_KEYS_PRESENT | Self::TRANSLATION_KEYS_16_BIT,
    };
    let wander =
      |frame: u32, component: usize| ((frame as f32 * 0.21 + (bone + component) as f32).sin() * 30000.0) as i16;

    keys.push(flags);

    if flags & Self::ROTATION_KEYS_ABSENT != 0 {
      (0..4).for_each(|component| keys.extend(wander(0, component).to_le_bytes()));
    } else {
      // Checksum the engine compares runs by, not read by this crate.
      keys.extend(0xDEAD_BEEF_u32.to_le_bytes());

      for frame in 0..self.frames {
        (0..4).for_each(|component| keys.extend(wander(frame, component).to_le_bytes()));
      }
    }

    if flags & Self::TRANSLATION_KEYS_PRESENT != 0 {
      keys.extend(0xFEED_FACE_u32.to_le_bytes());

      for frame in 0..self.frames {
        for component in 0..3 {
          if flags & Self::TRANSLATION_KEYS_16_BIT != 0 {
            keys.extend(wander(frame, component).to_le_bytes());
          } else {
            keys.push((wander(frame, component) >> 8) as u8);
          }
        }
      }

      // Scale of the keys.
      keys.extend([0.001_f32, 0.002, 0.001].into_iter().flat_map(f32::to_le_bytes));
    }

    // Offset of the keys.
    keys.extend([0.0_f32, 0.1, 0.0].into_iter().flat_map(f32::to_le_bytes));
  }
}
