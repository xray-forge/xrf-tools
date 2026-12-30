use xray_skeleton::fixtures::SkeletonMotionFixture;
use xray_skeleton::{SkeletonMotionBank, SkeletonPart, SkeletonPartBone};
use xrf_error::XrfResult;
use xrf_math::glam::{Quat, Vec3};

/// Motion bank over the bones of [`crate::fixtures::PartFixture::render_model`], all its motions with the same keys.
///
/// The first bone turns, the second is held, and the third turns and moves. The partitions name them in another order
/// than the model does.
pub struct BankFixture {
  pub motions: Vec<String>,
  pub frames: i16,
  /// Translation at which the second bone is held.
  pub held: [f32; 3],
  /// Whether the other bones are held too.
  pub is_still: bool,
}

impl BankFixture {
  /// Key runs of the three bones.
  const RUNS: [u32; 3] = [1, 2, 0];
  /// Flags of a key run, as `SkeletonMotions.hpp` names them.
  const TRANSLATION_KEYS_PRESENT: u8 = 1 << 0;
  const ROTATION_KEYS_ABSENT: u8 = 1 << 1;
  const TRANSLATION_KEYS_16_BIT: u8 = 1 << 2;

  /// Creates a bank of `motions` with five frames each.
  pub fn new(motions: &[&str]) -> Self {
    Self {
      motions: motions.iter().map(|it| String::from(*it)).collect(),
      frames: 5,
      held: [0.1, 0.2, 0.3],
      is_still: false,
    }
  }

  /// Creates the bank.
  pub fn create(&self) -> SkeletonMotionBank {
    let bone = |bone: usize| SkeletonPartBone {
      name: SkeletonMotionFixture::render_bone_name(bone),
      run: Self::RUNS[bone],
    };
    let mut bank: SkeletonMotionBank = SkeletonMotionFixture {
      bones: Self::RUNS.len(),
      frames: self.frames as u32,
    }
    .render_bank(self.motions.iter().cloned());

    bank.parts = vec![
      SkeletonPart {
        name: String::from("legs"),
        bones: vec![bone(2), bone(0)],
      },
      SkeletonPart {
        name: String::from("torso"),
        bones: vec![bone(1)],
      },
    ];

    let keys: Vec<u8> = self.render_keys();

    for motion in &mut bank.motions {
      motion.payload.keys.clone_from(&keys);
    }

    bank
  }

  /// Renders the bank as an `.omf` file.
  ///
  /// # Errors
  ///
  /// Returns an error when a chunk cannot be written.
  pub fn render(&self) -> XrfResult<Vec<u8>> {
    let mut bytes: Vec<u8> = Vec::new();

    self.create().write_to(&mut bytes)?;

    Ok(bytes)
  }

  /// Renders the runs in their own order: of the third bone, the first and the second.
  fn render_keys(&self) -> Vec<u8> {
    let mut held: Vec<u8> = vec![Self::ROTATION_KEYS_ABSENT];

    Self::render_rotation(Vec3::new(0.0, 1.0, 1.0), 1, &mut held);
    Self::render_floats(self.held, &mut held);

    if self.is_still {
      return held.repeat(Self::RUNS.len());
    }

    let mut keys: Vec<u8> = vec![Self::TRANSLATION_KEYS_PRESENT | Self::TRANSLATION_KEYS_16_BIT];

    // Checksum the engine compares runs by.
    keys.extend([0; 4]);
    (0..self.frames).for_each(|frame| Self::render_rotation(Vec3::new(1.0, 2.0, 3.0), frame, &mut keys));
    keys.extend([0; 4]);

    for frame in 0..self.frames {
      [100 * frame, -50 * frame, 10]
        .iter()
        .for_each(|it| keys.extend(it.to_le_bytes()));
    }

    // Scale and offset of the keys.
    Self::render_floats([0.001, 0.002, 0.003], &mut keys);
    Self::render_floats([0.4, 0.5, 0.6], &mut keys);

    keys.push(0);
    keys.extend([0; 4]);
    (0..self.frames).for_each(|frame| Self::render_rotation(Vec3::new(-2.0, 1.0, 0.5), frame, &mut keys));
    Self::render_floats([0.7, 0.8, 0.9], &mut keys);

    keys.extend(held);

    keys
  }

  /// Renders the key of `frame` in a turn about `axis`. Every other key is the same rotation with all signs turned.
  fn render_rotation(axis: Vec3, frame: i16, keys: &mut Vec<u8>) {
    let sign: f32 = if frame % 2 == 0 { 1.0 } else { -1.0 };

    for component in Quat::from_axis_angle(axis.normalize(), 0.3 * f32::from(frame + 1)).to_array() {
      keys.extend(((sign * component * 32767.0) as i16).to_le_bytes());
    }
  }

  fn render_floats(values: [f32; 3], keys: &mut Vec<u8>) {
    keys.extend(values.into_iter().flat_map(f32::to_le_bytes));
  }
}
