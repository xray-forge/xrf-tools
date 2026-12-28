use std::io::Write;

use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_bytes::DeclaredCount;
use xrf_error::{XrfError, XrfResult};
use xrf_math::{Quaternion, Vector3d};

use crate::motions::{SkeletonBoneMotion, SkeletonMotionCursor};

/// Payload of one motion, chunk `n + 1` of the motions chunk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkeletonMotionPayload {
  /// Label stored before the keys, kept as is; it is not the motion's name.
  pub label: String,
  /// Declared number of frames; every keyed stream stores one key per frame.
  pub count: u32,
  /// One key run per bone, each starting with its flags byte, in the order of [`crate::SkeletonPartBone::run`].
  pub keys: Vec<u8>,
}

impl SkeletonMotionPayload {
  /// Frames per second of every motion, `SAMPLE_FPS` (`SkeletonMotionDefs.hpp:8`).
  pub const SAMPLE_FPS: f32 = 30.0;

  /// Run flag for a following translation stream, `flTKeyPresent` (`SkeletonMotions.hpp:21`).
  const TRANSLATION_KEYS_PRESENT: u8 = 1 << 0;
  /// Run flag for a single rotation key instead of a stream, `flRKeyAbsent`.
  const ROTATION_KEYS_ABSENT: u8 = 1 << 1;
  /// Run flag for 16-bit translation keys instead of 8-bit ones, `flTKey16IsBit`.
  const TRANSLATION_KEYS_16_BIT: u8 = 1 << 2;

  /// Returns the motion's duration in seconds at [`Self::SAMPLE_FPS`].
  pub fn get_duration_seconds(&self) -> f32 {
    self.count as f32 / Self::SAMPLE_FPS
  }

  /// Decodes the key runs of `bone_count` bones, in payload order.
  ///
  /// # Errors
  ///
  /// Returns an error when the payload ends early or holds bytes past the last bone's keys, or when a motion declaring
  /// no frames carries a keyed stream.
  pub fn decode_bone_motions(&self, bone_count: usize) -> XrfResult<Vec<SkeletonBoneMotion>> {
    let mut cursor: SkeletonMotionCursor<'_> = SkeletonMotionCursor::new(&self.keys);

    // The bone count is the caller's, so it is bounded by the remaining keys.
    let mut bones: Vec<SkeletonBoneMotion> =
      DeclaredCount::new(bone_count as u64, "skeleton motion bones").reserve(cursor.remaining() as u64, 1)?;

    for _ in 0..bone_count {
      let flags: u8 = cursor.read_u8()?;

      bones.push(self.decode_bone(&mut cursor, flags)?);
    }

    if !cursor.is_exhausted() {
      // The caller adds the motion's name, which the payload does not hold.
      return Err(XrfError::invalid(format!(
        "Motion payload has {} bytes left after {} bones, so the bone count does not match the payload",
        cursor.remaining(),
        bone_count
      )));
    }

    Ok(bones)
  }

  fn decode_bone(&self, cursor: &mut SkeletonMotionCursor<'_>, flags: u8) -> XrfResult<SkeletonBoneMotion> {
    let count: usize = self.count as usize;
    let rotations: Vec<Quaternion> = if flags & Self::ROTATION_KEYS_ABSENT != 0 {
      // A held bone stores one key and no checksum.
      vec![cursor.read_rotation()?]
    } else {
      self.ensure_keyed_frames("rotation keys")?;

      cursor.skip(SkeletonMotionCursor::CHECKSUM_SIZE)?;

      // Collecting a range reserves its whole length, so the frame count is checked against the keys first.
      DeclaredCount::new(count as u64, "skeleton motion rotation keys").ensure_fits(
        cursor.remaining() as u64,
        SkeletonMotionCursor::ROTATION_KEY_SIZE as u64,
      )?;

      (0..count).map(|_| cursor.read_rotation()).collect::<XrfResult<_>>()?
    };

    if flags & Self::TRANSLATION_KEYS_PRESENT == 0 {
      // Without a stream the bone stays at its offset for the whole motion.
      return Ok(SkeletonBoneMotion {
        rotations,
        translations: vec![cursor.read_vector()?],
      });
    }

    self.ensure_keyed_frames("translation keys")?;

    cursor.skip(SkeletonMotionCursor::CHECKSUM_SIZE)?;

    let is_16_bit: bool = flags & Self::TRANSLATION_KEYS_16_BIT != 0;
    let translation_key_size: usize = if is_16_bit {
      SkeletonMotionCursor::TRANSLATION_KEY_16_SIZE
    } else {
      SkeletonMotionCursor::TRANSLATION_KEY_8_SIZE
    };

    DeclaredCount::new(count as u64, "skeleton motion translation keys")
      .ensure_fits(cursor.remaining() as u64, translation_key_size as u64)?;

    let quantised: Vec<[f32; 3]> = match is_16_bit {
      true => (0..count)
        .map(|_| cursor.read_translation_key_16())
        .collect::<XrfResult<_>>()?,
      false => (0..count)
        .map(|_| cursor.read_translation_key_8())
        .collect::<XrfResult<_>>()?,
    };

    // Scale and offset follow the stream, so the keys stay quantised until here.
    let size: Vector3d = cursor.read_vector()?;
    let initial: Vector3d = cursor.read_vector()?;

    Ok(SkeletonBoneMotion {
      rotations,
      translations: quantised
        .into_iter()
        .map(|key| Vector3d {
          x: key[0] * size.x + initial.x,
          y: key[1] * size.y + initial.y,
          z: key[2] * size.z + initial.z,
        })
        .collect(),
    })
  }

  /// Fails when a motion declaring no frames has a keyed stream.
  fn ensure_keyed_frames(&self, what: &str) -> XrfResult {
    if self.count == 0 {
      return Err(XrfError::invalid(format!(
        "Motion declares zero frames but a bone carries {what}, which store one key a frame"
      )));
    }

    Ok(())
  }
}

impl ChunkReadWrite for SkeletonMotionPayload {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let label: String = reader.read_w1251_string()?;
    let count: u32 = reader.read_u32()?;
    let keys: Vec<u8> = reader.read_remaining()?;

    reader.ensure_read("Chunk data should be read for SkeletonMotionPayload")?;

    Ok(Self { label, count, keys })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_w1251_string(&self.label)?;
    writer.write_u32(self.count)?;
    writer.write_all(&self.keys)?;

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xray_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter, XrayWrite};
  use xrf_error::XrfResult;
  use xrf_testing::{FileSlice, GeneratedResources};

  use crate::motions::{SkeletonBoneMotion, SkeletonMotionCursor, SkeletonMotionPayload};

  struct BoneRun {
    bytes: Vec<u8>,
  }

  impl BoneRun {
    fn animated(count: usize) -> Self {
      let mut bytes: Vec<u8> =
        vec![SkeletonMotionPayload::TRANSLATION_KEYS_PRESENT | SkeletonMotionPayload::TRANSLATION_KEYS_16_BIT];

      // A checksum, then one rotation key per frame.
      bytes.write_u32(0xDEAD_BEEF).unwrap();

      let frames: i16 = i16::try_from(count).unwrap();

      for frame in 0..frames {
        for component in 0..4_i16 {
          bytes.write_i16((frame + 1) * (component + 1)).unwrap();
        }
      }

      bytes.write_u32(0xFEED_FACE).unwrap();

      for frame in 0..frames {
        for component in 0..3_i16 {
          bytes.write_i16(frame * 10 + component).unwrap();
        }
      }

      // Scale, then offset, after the stream.
      for value in [2.0_f32, 4.0, 8.0, 100.0, 200.0, 300.0] {
        bytes.write_f32(value).unwrap();
      }

      Self { bytes }
    }

    fn held() -> Self {
      let mut bytes: Vec<u8> = vec![SkeletonMotionPayload::ROTATION_KEYS_ABSENT];

      for component in 0..4 {
        bytes.write_i16(component + 1).unwrap();
      }

      for value in [7.0_f32, 8.0, 9.0] {
        bytes.write_f32(value).unwrap();
      }

      Self { bytes }
    }
  }

  fn mock_motion(count: u32, runs: Vec<BoneRun>) -> SkeletonMotionPayload {
    SkeletonMotionPayload {
      label: String::from("test_motion"),
      count,
      keys: runs.into_iter().flat_map(|run| run.bytes).collect(),
    }
  }

  #[test]
  fn reads_and_writes_the_label_count_and_keys_as_stored() -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();
    let filename: String = GeneratedResources::sample_name(file!(), "read_write.chunk");

    let original: SkeletonMotionPayload = SkeletonMotionPayload {
      label: String::from("ak74_draw"),
      count: 32,
      keys: vec![1, 2, 3, 4, 5, 6, 7, 8, 9],
    };

    original.write(&mut writer)?;

    // 9 label bytes + 1 terminator + 4 count bytes + 9 key bytes.
    assert_eq!(writer.bytes_written(), 9 + 1 + 4 + 9);

    writer.flush_chunk_into(&mut GeneratedResources::overwrite(&filename)?, 0)?;

    let file: FileSlice = GeneratedResources::open_slice(&filename)?;
    let mut reader: ChunkReader = ChunkReader::from_slice(file)?.read_child_by_index(0)?;

    assert_eq!(SkeletonMotionPayload::read(&mut reader)?, original);

    Ok(())
  }

  #[test]
  fn decodes_a_rotation_stream_by_dequantising_every_component() {
    let motion: SkeletonMotionPayload = mock_motion(2, vec![BoneRun::animated(2)]);
    let bones: Vec<SkeletonBoneMotion> = motion.decode_bone_motions(1).expect("one bone decodes");

    assert_eq!(bones[0].rotations.len(), 2);
    assert_eq!(bones[0].rotations[0].x, 1.0 / SkeletonMotionCursor::KEY_QUANT);
    assert_eq!(bones[0].rotations[0].w, 4.0 / SkeletonMotionCursor::KEY_QUANT);
    assert_eq!(bones[0].rotations[1].x, 2.0 / SkeletonMotionCursor::KEY_QUANT);
    assert_eq!(bones[0].rotations[1].w, 8.0 / SkeletonMotionCursor::KEY_QUANT);
  }

  #[test]
  fn scales_and_offsets_every_translation_key() {
    // `T = key * size + init`.
    let motion: SkeletonMotionPayload = mock_motion(2, vec![BoneRun::animated(2)]);
    let bones: Vec<SkeletonBoneMotion> = motion.decode_bone_motions(1).expect("one bone decodes");

    assert_eq!(bones[0].translations.len(), 2);
    assert_eq!(
      bones[0].translations[0],
      xrf_math::Vector3d {
        x: 100.0,
        y: 204.0,
        z: 316.0
      }
    );
    assert_eq!(
      bones[0].translations[1],
      xrf_math::Vector3d {
        x: 120.0,
        y: 244.0,
        z: 396.0
      }
    );
  }

  #[test]
  fn a_held_bone_carries_one_key_and_its_offset() {
    // A held bone has no checksum before its rotation and no stream before its offset.
    let motion: SkeletonMotionPayload = mock_motion(4, vec![BoneRun::held()]);
    let bones: Vec<SkeletonBoneMotion> = motion.decode_bone_motions(1).expect("one bone decodes");

    assert_eq!(bones[0].rotations.len(), 1);
    assert_eq!(
      bones[0].translations,
      vec![xrf_math::Vector3d { x: 7.0, y: 8.0, z: 9.0 }]
    );
    assert_eq!(
      bones[0].get_rotation(99),
      bones[0].rotations[0],
      "expect a held key to answer any frame"
    );
  }

  #[test]
  fn reads_each_bones_flags_ahead_of_its_run() {
    // Every run starts with its own flags, the first included.
    let motion: SkeletonMotionPayload =
      mock_motion(2, vec![BoneRun::animated(2), BoneRun::held(), BoneRun::animated(2)]);
    let bones: Vec<SkeletonBoneMotion> = motion.decode_bone_motions(3).expect("three bones decode");

    assert_eq!(bones[0].rotations.len(), 2);
    assert_eq!(bones[1].rotations.len(), 1, "expect the middle bone to be held");
    assert_eq!(bones[2].rotations.len(), 2);
  }

  #[test]
  fn decodes_no_bones_from_an_empty_payload() {
    let motion: SkeletonMotionPayload = mock_motion(1, vec![]);

    assert_eq!(motion.decode_bone_motions(0).expect("no bones decode"), vec![]);
  }

  #[test]
  fn refuses_a_bone_count_the_payload_does_not_match() {
    // The payload stores no bone count, so a wrong one shows only as leftover bytes.
    let motion: SkeletonMotionPayload = mock_motion(2, vec![BoneRun::animated(2), BoneRun::held()]);

    let error: String = motion
      .decode_bone_motions(1)
      .expect_err("expect a leftover payload to be refused")
      .to_string();

    assert!(
      error.contains("bytes left after 1 bones"),
      "unexpected message: {error}"
    );
  }

  #[test]
  fn refuses_a_payload_that_ends_early() {
    let mut motion: SkeletonMotionPayload = mock_motion(2, vec![BoneRun::animated(2)]);

    motion.keys.truncate(5);

    assert!(motion.decode_bone_motions(1).is_err());
  }

  #[test]
  fn reports_duration_from_the_sample_rate() {
    assert_eq!(mock_motion(30, vec![]).get_duration_seconds(), 1.0);
    assert_eq!(mock_motion(15, vec![]).get_duration_seconds(), 0.5);
  }

  #[test]
  fn rejects_a_bone_count_larger_than_the_payload_before_reserving_it() {
    let motion: SkeletonMotionPayload = mock_motion(1, vec![BoneRun::held()]);

    let error: String = motion
      .decode_bone_motions(10_000)
      .expect_err("expect the supplied bone count to exceed the payload")
      .to_string();

    assert!(
      error.contains("skeleton motion bones declares 10000 entries"),
      "Unexpected error: {error}"
    );
  }

  #[test]
  fn rejects_a_keyed_rotation_stream_on_a_motion_declaring_no_frames() {
    // Zero frames consume the whole run and leave empty streams, which the clamping accessors would index.
    let motion: SkeletonMotionPayload = mock_motion(0, vec![BoneRun::animated(0)]);

    let error: String = motion
      .decode_bone_motions(1)
      .expect_err("expect a zero frame keyed motion to be refused")
      .to_string();

    assert!(
      error.contains("declares zero frames but a bone carries rotation keys"),
      "Unexpected error: {error}"
    );
  }

  #[test]
  fn rejects_a_keyed_translation_stream_on_a_motion_declaring_no_frames() {
    // A held rotation passes the first guard, so the translation stream needs its own.
    let mut keys: Vec<u8> =
      vec![SkeletonMotionPayload::ROTATION_KEYS_ABSENT | SkeletonMotionPayload::TRANSLATION_KEYS_PRESENT];

    keys.extend([0; 8 + 4 + 12 + 12]);

    let motion: SkeletonMotionPayload = SkeletonMotionPayload {
      label: String::from("test_motion"),
      count: 0,
      keys,
    };

    let error: String = motion
      .decode_bone_motions(1)
      .expect_err("expect a zero frame keyed motion to be refused")
      .to_string();

    assert!(
      error.contains("declares zero frames but a bone carries translation keys"),
      "Unexpected error: {error}"
    );
  }

  #[test]
  fn accepts_a_held_bone_on_a_motion_declaring_no_frames() {
    // A held stream stores one key for any frame count, so zero frames are valid.
    let motion: SkeletonMotionPayload = mock_motion(0, vec![BoneRun::held()]);
    let bones: Vec<SkeletonBoneMotion> = motion.decode_bone_motions(1).expect("one bone decodes");

    assert_eq!(bones[0].rotations.len(), 1);
    assert_eq!(
      bones[0].translations,
      vec![xrf_math::Vector3d { x: 7.0, y: 8.0, z: 9.0 }]
    );
  }

  #[test]
  fn rejects_a_rotation_frame_count_larger_than_the_payload_before_reserving_it() {
    let motion: SkeletonMotionPayload = SkeletonMotionPayload {
      label: String::from("test_motion"),
      count: u32::MAX,
      keys: vec![0; 9],
    };

    let error: String = motion
      .decode_bone_motions(1)
      .expect_err("expect the declared frame count to exceed the payload")
      .to_string();

    assert!(
      error.contains("skeleton motion rotation keys declares 4294967295 entries"),
      "Unexpected error: {error}"
    );
  }

  #[test]
  fn rejects_a_translation_frame_count_larger_than_the_payload_before_reserving_it() {
    let mut keys: Vec<u8> =
      vec![SkeletonMotionPayload::ROTATION_KEYS_ABSENT | SkeletonMotionPayload::TRANSLATION_KEYS_PRESENT];

    keys.extend([0; 12]);

    let motion: SkeletonMotionPayload = SkeletonMotionPayload {
      label: String::from("test_motion"),
      count: u32::MAX,
      keys,
    };

    let error: String = motion
      .decode_bone_motions(1)
      .expect_err("expect the declared frame count to exceed the payload")
      .to_string();

    assert!(
      error.contains("skeleton motion translation keys declares 4294967295 entries"),
      "Unexpected error: {error}"
    );
  }
}
