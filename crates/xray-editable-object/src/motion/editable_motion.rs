use xray_animation_envelope::AnimationEnvelope;
use xray_chunk::{
  ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, InMemoryChunkDataSource, XrayRead, XrayWrite,
};
use xray_skeleton::SkeletonMotionMark;
use xrf_bytes::FormatWidth;
use xrf_error::{XrfError, XrfResult};

use crate::motion::editable_bone_motion::EditableBoneMotion;

/// Skeleton motion stored in an object, `CSMotion` in `EOBJ_CHUNK_SMOTIONS`.
///
/// Versions 4 to 7 are read, but [`Self::write_list`] writes only version 7, as the SDK does, so the object keeps the
/// stored bytes.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableMotion {
  pub name: String,
  pub frame_start: i32,
  pub frame_end: i32,
  pub fps: f32,
  /// Version of the stored layout.
  pub version: u16,
  /// `ESMFlags`, a set of the `*_FLAG` constants and the bits they do not name.
  pub flags: u8,
  /// Bone part the motion plays on, `BI_NONE` for all.
  pub bone_or_part: u16,
  pub speed: f32,
  pub accrue: f32,
  pub falloff: f32,
  pub power: f32,
  pub bones: Vec<EditableBoneMotion>,
  /// Named time intervals, stored from version 7.
  pub marks: Vec<SkeletonMotionMark>,
}

impl EditableMotion {
  /// Oldest version `CSMotion::Load` reads.
  pub const OLDEST_VERSION: u16 = 4;

  /// `EOBJ_SMOTION_VERSION`, the version the SDK saves.
  pub const CURRENT_VERSION: u16 = 7;

  /// First version with narrow bone envelopes (`CEnvelope::Load_2`).
  const NARROW_VERSION: u16 = 6;

  /// First version with marks.
  const MARKS_VERSION: u16 = 7;

  /// `esmFX`: the motion plays as an effect over others.
  pub const FX_FLAG: u8 = 1 << 0;

  /// `esmStopAtEnd`: the motion stops at its last frame.
  pub const STOP_AT_END_FLAG: u8 = 1 << 1;

  /// `esmRootMover`: the motion moves the whole object through its root.
  pub const ROOT_MOVER_FLAG: u8 = 1 << 5;

  /// Returns the number of frames, the first and last included, `CCustomMotion::Length`.
  pub fn get_length(&self) -> i64 {
    i64::from(self.frame_end) - i64::from(self.frame_start) + 1
  }

  /// Reads the motions of an `EOBJ_CHUNK_SMOTIONS`: a count, then each motion.
  ///
  /// # Errors
  ///
  /// Returns an error on a motion version outside [`Self::OLDEST_VERSION`] to [`Self::CURRENT_VERSION`], or bytes that
  /// end early or run on.
  pub fn read_list(bytes: &[u8]) -> XrfResult<Vec<Self>> {
    let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(bytes)?;
    let count: u32 = reader.read_u32()?;
    let mut motions: Vec<Self> = reader.reserve_declared(count.into(), 4 * 4 + 2, "embedded motions")?;

    for _ in 0..count {
      motions.push(Self::read(&mut reader)?);
    }

    reader.ensure_read("Expect the embedded motions to end with their last motion")?;

    Ok(motions)
  }

  /// Writes `motions` as the bytes of an `EOBJ_CHUNK_SMOTIONS`, all in version 7 whatever their stored version.
  ///
  /// # Errors
  ///
  /// Returns an error when a count does not fit its field, or the bytes do not write.
  pub fn write_list(motions: &[Self]) -> XrfResult<Vec<u8>> {
    let mut writer: ChunkWriter = ChunkWriter::new();

    writer.write_u32(u32::narrow(motions.len(), "embedded motions")?)?;

    for motion in motions {
      motion.write(&mut writer)?;
    }

    Ok(writer.into_bytes())
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_w1251_string(&self.name)?;
    writer.write_i32(self.frame_start)?;
    writer.write_i32(self.frame_end)?;
    writer.write_f32(self.fps)?;
    writer.write_u16(Self::CURRENT_VERSION)?;
    writer.write_u8(self.flags)?;
    writer.write_u16(self.bone_or_part)?;
    writer.write_f32(self.speed)?;
    writer.write_f32(self.accrue)?;
    writer.write_f32(self.falloff)?;
    writer.write_f32(self.power)?;
    writer.write_u16(
      u16::try_from(self.bones.len())
        .map_err(|_| XrfError::invalid(format!("Motion '{}' moves more bones than a u16 counts", self.name)))?,
    )?;

    for bone in &self.bones {
      writer.write_w1251_string(&bone.name)?;
      writer.write_u8(bone.flags)?;

      for channel in &bone.channels {
        channel.write(writer)?;
      }
    }

    writer.write_u32(u32::narrow(self.marks.len(), "motion marks")?)?;

    for mark in &self.marks {
      mark.write(writer)?;
    }

    Ok(())
  }

  /// Reads one motion, as `CSMotion::Load` does.
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let name: String = reader.read_w1251_string()?;
    let frame_start: i32 = reader.read_i32()?;
    let frame_end: i32 = reader.read_i32()?;
    let fps: f32 = reader.read_f32()?;
    let version: u16 = reader.read_u16()?;

    if !(Self::OLDEST_VERSION..=Self::CURRENT_VERSION).contains(&version) {
      return Err(XrfError::unsupported(format!(
        "Motion '{name}' is of version {version}, where the SDK reads {} to {}",
        Self::OLDEST_VERSION,
        Self::CURRENT_VERSION
      )));
    }

    let mut motion: Self = Self {
      name,
      frame_start,
      frame_end,
      fps,
      version,
      flags: 0,
      bone_or_part: 0,
      speed: 0.0,
      accrue: 0.0,
      falloff: 0.0,
      power: 0.0,
      bones: Vec::new(),
      marks: Vec::new(),
    };

    let count: usize = match version {
      4 => {
        motion.bone_or_part = (reader.read_u32()? & 0xFFFF) as u16;

        if reader.read_u8()? != 0 {
          motion.flags |= Self::FX_FLAG;
        }

        if reader.read_u8()? != 0 {
          motion.flags |= Self::STOP_AT_END_FLAG;
        }

        motion.read_parameters::<D>(reader)?;
        reader.read_u32()? as usize
      }
      5 => {
        motion.flags = reader.read_u32()? as u8;
        motion.bone_or_part = (reader.read_u32()? & 0xFFFF) as u16;
        motion.read_parameters::<D>(reader)?;
        reader.read_u32()? as usize
      }
      _ => {
        motion.flags = reader.read_u8()?;
        motion.bone_or_part = reader.read_u16()?;
        motion.read_parameters::<D>(reader)?;
        usize::from(reader.read_u16()?)
      }
    };

    motion.bones = reader.reserve_declared(count as u64, 1 + 6, "motion bones")?;

    for index in 0..count {
      motion.bones.push(motion.read_bone::<D>(reader, index)?);
    }

    if version >= Self::MARKS_VERSION {
      let count: u32 = reader.read_u32()?;

      motion.marks = reader.reserve_declared(count.into(), SkeletonMotionMark::MIN_SERIALIZED_SIZE, "motion marks")?;

      for _ in 0..count {
        motion.marks.push(SkeletonMotionMark::read(reader)?);
      }
    }

    Ok(motion)
  }

  /// Reads speed, accrue, falloff and power, stored in this order by every version.
  fn read_parameters<D: ChunkDataSource>(&mut self, reader: &mut ChunkReader<D>) -> XrfResult {
    self.speed = reader.read_f32()?;
    self.accrue = reader.read_f32()?;
    self.falloff = reader.read_f32()?;
    self.power = reader.read_f32()?;

    Ok(())
  }

  fn read_bone<D: ChunkDataSource>(&self, reader: &mut ChunkReader<D>, index: usize) -> XrfResult<EditableBoneMotion> {
    let (name, flags): (String, u8) = match self.version {
      4 => (index.to_string(), reader.read_u32()? as u8),
      5 => (reader.read_w1251_string()?, reader.read_u32()? as u8),
      _ => (reader.read_w1251_string()?, reader.read_u8()?),
    };
    let mut channels: [AnimationEnvelope; 6] = Default::default();

    for channel in &mut channels {
      *channel = if self.version >= Self::NARROW_VERSION {
        AnimationEnvelope::read::<D>(reader)?
      } else {
        AnimationEnvelope::read_wide::<D>(reader)?
      };
    }

    Ok(EditableBoneMotion { name, flags, channels })
  }
}
