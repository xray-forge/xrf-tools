use xrf_chunk::XrayWrite;
use xrf_error::{XrfError, XrfResult};
use xrf_hash::Crc32;
use xrf_math::{Quaternion, Vector3d};

use crate::object::compile::packing_method::PackingMethod;

/// One bone's run of keys in an OGF motion, as `CExportSkeleton::ExportMotionKeys` writes it: the rotation of every
/// frame quantised to 16 bits, or one key where it never changes, then the translation quantised within its range to 8
/// or 16 bits, or the mean where it never leaves a millimetre of it.
///
/// An exact compile writes the same stream, but rounds to the nearest step, takes 16 bits wherever 8 would move a
/// translation, and holds only one that truly stays: a position read from such keys stands on their steps already, where
/// the export's cut towards zero drops it by one, up to a centimetre.
pub(crate) struct MotionKeys {
  packing: PackingMethod,
}

impl MotionKeys {
  /// `KEY_Quant`: a rotation component's step.
  const ROTATION_QUANT: f32 = 32767.0;

  /// The steps a translation key counts to either side of the middle, in 8 bits and in 16.
  const TRANSLATION_STEPS_8_BIT: f32 = 127.0;
  const TRANSLATION_STEPS_16_BIT: f32 = 32767.0;

  /// A translation whose box's half extent is longer than this takes 16 bit keys.
  const WIDE_TRANSLATION: f32 = 1.5;

  /// `EPS_L`: a translation this close to the mean on every axis does not move.
  const STILL_TRANSLATION: f32 = 0.001;

  /// How far 8 bits, or holding it still, may leave a translation of an exact compile: a hundredth of a millimetre.
  const EXACT_TRANSLATION: f32 = 1e-5;

  /// `flTKeyPresent`.
  const TRANSLATION_KEYS_PRESENT: u8 = 1 << 0;
  /// `flRKeyAbsent`.
  const ROTATION_KEYS_ABSENT: u8 = 1 << 1;
  /// `flTKey16IsBit`.
  const TRANSLATION_KEYS_16_BIT: u8 = 1 << 2;

  pub(crate) const fn new(packing: PackingMethod) -> Self {
    Self { packing }
  }

  /// A rotation as its key stores it, each component by [`Self::get_key`].
  pub(crate) fn quantize_rotation(&self, rotation: &Quaternion) -> [i16; 4] {
    [rotation.x, rotation.y, rotation.z, rotation.w]
      .map(|component| self.get_key(component * Self::ROTATION_QUANT).clamp(-32767, 32767) as i16)
  }

  /// Appends a bone's run over its frames, one rotation and translation each.
  ///
  /// # Errors
  ///
  /// Returns an error for a run of no frames, or of more rotations than translations or fewer, and when the bytes do
  /// not write.
  pub(crate) fn write(&self, output: &mut Vec<u8>, rotations: &[[i16; 4]], translations: &[Vector3d]) -> XrfResult {
    let frames: usize = translations.len();

    if frames == 0 || rotations.len() != frames {
      return Err(XrfError::invalid(format!(
        "A bone's motion keys take a rotation and a translation each frame, not {} and {frames}",
        rotations.len()
      )));
    }

    let mut mean: Vector3d = Vector3d::ZERO;
    let (mut low, mut high): (Vector3d, Vector3d) = (translations[0], translations[0]);

    for translation in translations {
      mean = &mean + translation;
      low = low.min(translation);
      high = high.max(translation);
    }

    let mean: Vector3d = Vector3d::new(mean.x / frames as f32, mean.y / frames as f32, mean.z / frames as f32);
    let center: Vector3d = &(&high + &low) * 0.5;
    let reach: Vector3d = &(&high - &low) * 0.5;
    let (still, is_wide): (f32, bool) = match self.packing {
      PackingMethod::ActorEditor => (Self::STILL_TRANSLATION, reach.length() > Self::WIDE_TRANSLATION),
      PackingMethod::Exact => (
        Self::EXACT_TRANSLATION,
        !self.is_kept_by_8_bits(translations, &center, &reach),
      ),
    };
    let is_moving: bool = translations.iter().any(|translation| {
      (mean.x - translation.x).abs() >= still
        || (mean.y - translation.y).abs() >= still
        || (mean.z - translation.z).abs() >= still
    });
    let is_turning: bool = rotations.iter().any(|rotation| *rotation != rotations[0]);

    output.write_u8(
      if is_moving { Self::TRANSLATION_KEYS_PRESENT } else { 0 }
        | if is_turning { 0 } else { Self::ROTATION_KEYS_ABSENT }
        | if is_wide { Self::TRANSLATION_KEYS_16_BIT } else { 0 },
    )?;

    if is_turning {
      let mut keys: Vec<u8> = Vec::with_capacity(rotations.len() * 8);

      for component in rotations.iter().flatten() {
        keys.write_i16(*component)?;
      }

      Self::write_checked(output, &keys)?;
    } else {
      for component in rotations[0] {
        output.write_i16(component)?;
      }
    }

    if !is_moving {
      return Self::write_vector(output, &mean);
    }

    let steps: f32 = if is_wide {
      Self::TRANSLATION_STEPS_16_BIT
    } else {
      Self::TRANSLATION_STEPS_8_BIT
    };
    let mut keys: Vec<u8> = Vec::with_capacity(frames * if is_wide { 6 } else { 3 });

    for translation in translations {
      for (offset, reach) in (translation - &center).to_array().into_iter().zip(reach.to_array()) {
        let key: i32 = self.get_translation_key(offset, reach, steps);

        if is_wide {
          keys.write_i16(key as i16)?;
        } else {
          keys.write_i8(key as i8)?;
        }
      }
    }

    Self::write_checked(output, &keys)?;
    Self::write_vector(
      output,
      &Vector3d::new(reach.x / steps, reach.y / steps, reach.z / steps),
    )?;
    Self::write_vector(output, &center)
  }

  /// Whether 8 bit keys give every translation back as near as an exact compile has it.
  fn is_kept_by_8_bits(&self, translations: &[Vector3d], center: &Vector3d, reach: &Vector3d) -> bool {
    let steps: f32 = Self::TRANSLATION_STEPS_8_BIT;

    translations.iter().all(|translation| {
      (translation - center)
        .to_array()
        .into_iter()
        .zip(reach.to_array())
        .all(|(offset, reach)| {
          let stored: f32 = self.get_translation_key(offset, reach, steps) as f32 * (reach / steps);

          (stored - offset).abs() <= Self::EXACT_TRANSLATION
        })
    })
  }

  /// The key of a translation `offset` from the middle of a range of `reach` to either side. An axis that never moves
  /// divides zero by zero, which the export stored as key 0.
  fn get_translation_key(&self, offset: f32, reach: f32, steps: f32) -> i32 {
    self
      .get_key(steps * offset / reach)
      .clamp(-(steps as i32), steps as i32)
  }

  /// The step a key stores `value` as: `int(value)`, towards zero, or the nearest where the compile is exact.
  /// Saturating, and `NaN` as 0, which is what the vanilla exports store for an axis that never moves.
  fn get_key(&self, value: f32) -> i32 {
    match self.packing {
      PackingMethod::ActorEditor => value as i32,
      PackingMethod::Exact => value.round() as i32,
    }
  }

  /// A stream led by its checksum, which the engine shares identical streams by.
  fn write_checked(output: &mut Vec<u8>, keys: &[u8]) -> XrfResult {
    output.write_u32(Crc32::of(keys))?;
    output.extend_from_slice(keys);

    Ok(())
  }

  fn write_vector(output: &mut Vec<u8>, vector: &Vector3d) -> XrfResult {
    for component in vector.to_array() {
      output.write_f32(component)?;
    }

    Ok(())
  }
}
