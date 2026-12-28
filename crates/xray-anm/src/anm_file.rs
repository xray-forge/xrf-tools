use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use xray_animation_envelope::{AnimationChannel, AnimationEnvelope, AnimationPlayback};
use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, open_file};
use xrf_math::Vector3d;

use crate::anm_channel::AnmChannel;
use crate::anm_pose::AnmPose;

/// Object motion file (`.anm`, `.anm1`), which the engine plays a camera effect or an animated object from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnmFile {
  /// Name the editor saved it under, empty in most shipped animations.
  pub name: String,
  /// First frame of the range, `iFrameStart`. Signed, because some shipped camera effects start at -1.
  pub frame_start: i32,
  /// Last frame of the range, `iFrameEnd`, played inclusively.
  pub frame_end: i32,
  /// Frames per second of the frame range.
  pub fps: f32,
  pub version: u16,
  /// Envelope of each channel, in the engine's order whatever order the version stores; index with
  /// [`AnmChannel::get_index`].
  pub channels: [AnimationEnvelope; 6],
}

impl AnmFile {
  /// `EOBJ_OMOTION`, the only chunk of an object motion file.
  pub const CHUNK_ID: u32 = 0x1100;

  /// Version that stores wide envelopes, `CEnvelope::Load_1`.
  pub const WIDE_VERSION: u16 = 3;

  /// Version that stores the pitch channel before the heading, as `COMotion::Load` reads it.
  pub const PITCH_FIRST_VERSION: u16 = 4;

  /// Version `COMotion::Save` writes, `EOBJ_OMOTION_VERSION`.
  pub const CURRENT_VERSION: u16 = 5;

  /// Versions that can be read, the same ones as `COMotion::Load` reads.
  pub const SUPPORTED_VERSIONS: [u16; 3] = [Self::WIDE_VERSION, Self::PITCH_FIRST_VERSION, Self::CURRENT_VERSION];

  /// Versions that can be written, each in its own channel order, so they round-trip byte for byte. The wide version is
  /// read-only.
  pub const WRITABLE_VERSIONS: [u16; 2] = [Self::PITCH_FIRST_VERSION, Self::CURRENT_VERSION];

  /// Frames per second used when a motion declares no usable rate, the initial value of `CCustomMotion`.
  pub const DEFAULT_FPS: f32 = 30.0;

  /// Reads an animation from a path.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened or is not a supported animation.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_file(open_file(path, "Animation file was not read")?)
  }

  /// Reads an animation from an open file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or is not a supported animation.
  pub fn read_from_file(file: File) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_file(file)?)
  }

  /// Reads an animation from bytes, such as an archive entry's.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a supported animation.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads an animation from a chunk reader over any data source.
  ///
  /// # Errors
  ///
  /// Returns an error when the motion chunk is absent, its version is unsupported, or its payload is not exactly six
  /// envelopes.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;

    Self::read_from_motion_chunk(&mut ChunkReader::find_required_by_id(&chunks, Self::CHUNK_ID)?)
  }

  /// Reads an animation from the motion chunk itself.
  ///
  /// # Errors
  ///
  /// Returns an error when the version is unsupported or the payload is not exactly six envelopes.
  pub fn read_from_motion_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let name: String = reader.read_w1251_string()?;
    let frame_start: i32 = reader.read_i32()?;
    let frame_end: i32 = reader.read_i32()?;
    let fps: f32 = reader.read_f32()?;
    let version: u16 = reader.read_u16()?;

    if !Self::SUPPORTED_VERSIONS.contains(&version) {
      return Err(XrfError::unsupported(format!(
        "Unexpected animation version {version} on read, only versions {:?} are implemented",
        Self::SUPPORTED_VERSIONS
      )));
    }

    let mut channels: [AnimationEnvelope; 6] = Default::default();

    for channel in Self::get_stored_order(version) {
      channels[channel.get_index()] = if version == Self::WIDE_VERSION {
        AnimationEnvelope::read_wide::<D>(reader)?
      } else {
        AnimationEnvelope::read::<D>(reader)?
      };
    }

    reader.ensure_read("Expect all data to be read from animation chunk")?;

    Ok(Self {
      name,
      frame_start,
      frame_end,
      fps,
      version,
      channels,
    })
  }

  /// Writes the whole file, one motion chunk as `COMotion::SaveMotion` writes it.
  ///
  /// # Errors
  ///
  /// Returns an error when the animation's version is not in [`Self::WRITABLE_VERSIONS`].
  pub fn write_to_bytes(&self) -> XrfResult<Vec<u8>> {
    let mut writer: ChunkWriter = ChunkWriter::new();

    self.write(&mut writer)?;

    writer.flush_chunk_into_buffer(Self::CHUNK_ID)
  }

  /// Writes the motion chunk's payload, in the channel order of its version.
  ///
  /// # Errors
  ///
  /// Returns an error when the animation's version is not in [`Self::WRITABLE_VERSIONS`].
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    if !Self::WRITABLE_VERSIONS.contains(&self.version) {
      return Err(XrfError::unsupported(format!(
        "Unexpected animation version {} on write, only versions {:?} are implemented",
        self.version,
        Self::WRITABLE_VERSIONS
      )));
    }

    writer.write_w1251_string(&self.name)?;
    writer.write_i32(self.frame_start)?;
    writer.write_i32(self.frame_end)?;
    writer.write_f32(self.fps)?;
    writer.write_u16(self.version)?;

    for channel in Self::get_stored_order(self.version) {
      self.get_channel(channel).write(writer)?;
    }

    Ok(())
  }

  /// Returns the order a version stores its channels in. `COMotion::Load` reads version 4's pitch before its heading,
  /// and every other version in the engine's order.
  const fn get_stored_order(version: u16) -> [AnmChannel; 6] {
    if version == Self::PITCH_FIRST_VERSION {
      [
        AnmChannel::PositionX,
        AnmChannel::PositionY,
        AnmChannel::PositionZ,
        AnmChannel::RotationPitch,
        AnmChannel::RotationHeading,
        AnmChannel::RotationBank,
      ]
    } else {
      AnmChannel::ALL
    }
  }
}

impl AnmFile {
  /// Returns the envelope of a channel.
  pub const fn get_channel(&self, channel: AnmChannel) -> &AnimationEnvelope {
    &self.channels[channel.get_index()]
  }

  /// Returns every envelope with its channel's display name, in the engine's order.
  pub fn get_channels(&self) -> Vec<AnimationChannel<'_>> {
    AnmChannel::ALL
      .into_iter()
      .map(|channel| AnimationChannel::new(channel.get_name(), self.get_channel(channel)))
      .collect()
  }

  /// Returns the number of frames in the range, `CCustomMotion::Length` (`xrCore/Animation/Motion.hpp`).
  ///
  /// Both ends are included, so 0 to 480 is 481 frames. A reversed range is 0 frames, and a count over `u32::MAX` is
  /// clamped to it.
  pub const fn get_frame_count(&self) -> u32 {
    let frames: i64 = self.frame_end as i64 - self.frame_start as i64 + 1;

    if frames <= 0 {
      0
    } else if frames > u32::MAX as i64 {
      u32::MAX
    } else {
      frames as u32
    }
  }

  /// Returns the duration in seconds, `CObjectAnimator::GetLength` (`xrEngine/ObjectAnimator.cpp`). It is one frame
  /// longer than the motion moves: a camera effect played once holds the last frame.
  pub fn get_duration_seconds(&self) -> f32 {
    self.get_frame_count() as f32 / self.get_fps()
  }

  /// Returns the frames per second, [`Self::DEFAULT_FPS`] when the file declares no usable rate.
  pub fn get_fps(&self) -> f32 {
    if self.fps > 0.0 { self.fps } else { Self::DEFAULT_FPS }
  }

  /// Returns the motion time, in seconds, that an object animator shows `elapsed` after `Play`.
  ///
  /// Time starts at the first frame (`SAnimParams::Set`). Past the last frame, `SAnimParams::Update` wraps a looped
  /// motion back by whole lengths and holds one played once. Lengths are wrapped before the time becomes seconds, so a
  /// looped motion does not drift.
  pub fn get_played_time(&self, elapsed: Duration, playback: AnimationPlayback) -> f32 {
    let fps: f32 = self.get_fps();
    let start: f32 = self.frame_start as f32 / fps;
    let end: f32 = self.frame_end as f32 / fps;

    // A motion of one frame has no length and holds that frame.
    let Some(period) = Duration::try_from_secs_f32(end - start)
      .ok()
      .filter(|period| !period.is_zero())
    else {
      return start;
    };

    if elapsed <= period {
      return start + elapsed.as_secs_f32();
    }

    match playback {
      AnimationPlayback::Once => end,
      AnimationPlayback::Looped => {
        start + Duration::from_nanos((elapsed.as_nanos() % period.as_nanos()) as u64).as_secs_f32()
      }
    }
  }

  /// Returns the object's pose at a time in seconds, `COMotion::_Evaluate`.
  pub fn evaluate(&self, time: f32) -> AnmPose {
    let channel = |channel: AnmChannel| self.get_channel(channel).evaluate(time);

    AnmPose {
      position: self.evaluate_position(time),
      rotation: Vector3d::new(
        channel(AnmChannel::RotationPitch),
        channel(AnmChannel::RotationHeading),
        channel(AnmChannel::RotationBank),
      ),
    }
  }

  /// Returns the object's position at a time in seconds, without evaluating its rotation.
  pub fn evaluate_position(&self, time: f32) -> Vector3d {
    let channel = |channel: AnmChannel| self.get_channel(channel).evaluate(time);

    Vector3d::new(
      channel(AnmChannel::PositionX),
      channel(AnmChannel::PositionY),
      channel(AnmChannel::PositionZ),
    )
  }

  /// Returns the number of keys across all channels.
  pub fn get_keys_count(&self) -> usize {
    self.channels.iter().map(|channel| channel.keys.len()).sum()
  }

  /// Returns whether any channel has a key. A file without keys is still well-formed.
  pub fn is_keyed(&self) -> bool {
    self.channels.iter().any(|channel| !channel.keys.is_empty())
  }
}
