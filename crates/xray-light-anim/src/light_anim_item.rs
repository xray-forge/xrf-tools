use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_bytes::FormatWidth;
use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};

use crate::light_anim_key::LightAnimKey;
use crate::light_anim_sample::LightAnimSample;

/// Colour animation, `CLAItem` (`xrEngine/LightAnimLibrary.cpp`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LightAnimItem {
  pub name: String,
  pub fps: f32,
  pub frame_count: u32,
  /// Keyed colours in stored order, which the SDK writes by frame; [`Self::to_loaded_keys`] gives the engine's view.
  pub keys: Vec<LightAnimKey>,
}

impl LightAnimItem {
  pub const COMMON_CHUNK_ID: u32 = 0x0001;
  pub const KEYS_CHUNK_ID: u32 = 0x0002;

  /// Frames per second of a new animation, `CLAItem::CLAItem`.
  pub const DEFAULT_FPS: f32 = 15.0;
  /// Frame count of a new animation.
  pub const DEFAULT_FRAME_COUNT: u32 = 1;

  /// Creates an animation as `ELightAnimLibrary::AppendItem` does without a source: the default rate and length, and
  /// one transparent black key at frame 0 (`CLAItem::InitDefault`).
  pub fn new(name: impl Into<String>) -> Self {
    Self {
      name: name.into(),
      fps: Self::DEFAULT_FPS,
      frame_count: Self::DEFAULT_FRAME_COUNT,
      keys: vec![LightAnimKey { frame: 0, color: 0 }],
    }
  }

  /// Reads one animation from its chunk.
  ///
  /// # Errors
  ///
  /// Returns an error when a chunk the engine asserts on is absent, or a chunk has the wrong contents.
  pub fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;

    let mut common: ChunkReader<D> = ChunkReader::find_required_by_id(&chunks, Self::COMMON_CHUNK_ID)?;
    let name: String = common.read_w1251_string()?;
    let fps: f32 = common.read_f32()?;
    let frame_count: u32 = common.read_u32()?;

    let mut keys: ChunkReader<D> = ChunkReader::find_required_by_id(&chunks, Self::KEYS_CHUNK_ID)?;
    let count: u32 = keys.read_u32()?;
    let mut read: Vec<LightAnimKey> =
      keys.reserve_declared(u64::from(count), LightAnimKey::SERIALIZED_SIZE, "light animation keys")?;

    for _ in 0..count {
      read.push(LightAnimKey {
        frame: keys.read_i32()?,
        color: keys.read_u32()?,
      });
    }

    keys.ensure_read("Expect all data to be read from light animation keys chunk")?;

    Ok(Self {
      name,
      fps,
      frame_count,
      keys: read,
    })
  }

  /// Writes the animation in the chunk order the library reads.
  ///
  /// # Errors
  ///
  /// Returns an error when the writer fails.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    let mut common: ChunkWriter = ChunkWriter::new();

    common.write_w1251_string(&self.name)?;
    common.write_f32(self.fps)?;
    common.write_u32(self.frame_count)?;
    common.flush_chunk_into(&mut writer.buffer, Self::COMMON_CHUNK_ID)?;

    let mut keys: ChunkWriter = ChunkWriter::new();

    keys.write_u32(u32::narrow(self.keys.len(), "light animation keys")?)?;

    for key in &self.keys {
      keys.write_i32(key.frame)?;
      keys.write_u32(key.color)?;
    }

    keys.flush_chunk_into(&mut writer.buffer, Self::KEYS_CHUNK_ID)?;

    Ok(())
  }

  /// Returns the length in seconds, frame count over rate, or `None` for a rate that is not positive.
  pub fn get_duration_seconds(&self) -> Option<f32> {
    (self.fps > 0.0).then_some(self.frame_count as f32 / self.fps)
  }

  /// Returns the keys as `CLAItem::Keys` holds them after `ELightAnimLibrary::Load`.
  ///
  /// They are ordered by signed frame, and a frame listed twice keeps the colour read last. For a library whose colours
  /// are stored as BGR (`is_bgr`), red and blue are exchanged.
  pub fn to_loaded_keys(&self, is_bgr: bool) -> Vec<LightAnimKey> {
    let load = |key: &LightAnimKey| if is_bgr { key.to_swapped_red_blue() } else { *key };

    // Every shipped animation stores its keys by frame, each once, and those load unchanged.
    if self.keys.is_sorted_by(|before, after| before.frame < after.frame) {
      return self.keys.iter().map(load).collect();
    }

    let loaded: BTreeMap<i32, LightAnimKey> = self.keys.iter().map(|key| (key.frame, load(key))).collect();

    loaded.into_values().collect()
  }

  /// Replaces the stored keys with [`Self::to_loaded_keys`], as `CLAItem::Save` writes them.
  pub fn normalize_keys(&mut self, is_bgr: bool) {
    self.keys = self.to_loaded_keys(is_bgr);
  }

  /// Returns the length in whole milliseconds, rounded down, as `CLAItem::Length_ms`, or `None` for a rate that is not
  /// positive.
  pub fn get_length_ms(&self) -> Option<u32> {
    self
      .get_duration_seconds()
      .map(|seconds| (seconds * 1000.0).floor() as u32)
  }

  /// Returns the colour at `frame`, as `CLAItem::InterpolateRGB`.
  ///
  /// The keys must hold the colours the engine uses: a version 1 library, or one put through
  /// [`crate::LightAnimFile::normalize`]. A key's frame gives its own colour, and a frame past the last key gives the
  /// last key's. Between two keys every channel, alpha included, becomes `byte / 255`, is mixed linearly in `f32`, and
  /// is stored as `floor(channel * 255)`.
  ///
  /// `None` where the engine asserts or reads past its keys: a frame past the frame count, no keys, or a frame before
  /// every key.
  pub fn interpolate_rgb(&self, frame: i32) -> Option<u32> {
    if i64::from(frame) > i64::from(self.frame_count) {
      return None;
    }

    let keys: Vec<LightAnimKey> = self.to_loaded_keys(false);
    let next: usize = keys.partition_point(|key| key.frame <= frame);

    match (next.checked_sub(1).map(|index| keys[index]), keys.get(next)) {
      (Some(on), _) if on.frame == frame => Some(on.color),
      (Some(last), None) => Some(last.color),
      (Some(from), Some(to)) => {
        let start: f32 = from.frame as f32;
        let blend: f32 = (frame as f32 - start) / (to.frame as f32 - start);

        Some(Self::blend(from.color, to.color, blend))
      }
      (None, _) => None,
    }
  }

  /// Returns [`Self::interpolate_rgb`] with red and blue exchanged, as `CLAItem::InterpolateBGR`, which lamps and other
  /// lights read.
  pub fn interpolate_bgr(&self, frame: i32) -> Option<u32> {
    self.interpolate_rgb(frame).map(LightAnimKey::swap_red_blue)
  }

  /// Returns the frame and colour `seconds` into the looping animation, as `CLAItem::CalculateRGB`.
  ///
  /// The frame is `floor((seconds mod length) * fps)`, negative for a negative time as with the engine's `fmodf`.
  /// `None` for a rate that is not positive, and wherever [`Self::interpolate_rgb`] returns `None`.
  pub fn calculate_rgb(&self, seconds: f32) -> Option<LightAnimSample> {
    let length: f32 = self.get_duration_seconds()?;
    let frame: i32 = ((seconds % length) * self.fps).floor() as i32;

    self
      .interpolate_rgb(frame)
      .map(|color| LightAnimSample { frame, color })
  }

  /// Returns [`Self::calculate_rgb`] with red and blue exchanged, as `CLAItem::CalculateBGR`.
  pub fn calculate_bgr(&self, seconds: f32) -> Option<LightAnimSample> {
    self.calculate_rgb(seconds).map(|sample| LightAnimSample {
      color: LightAnimKey::swap_red_blue(sample.color),
      ..sample
    })
  }

  /// Keys `color` at `frame`, replacing a key already there, as `CLAItem::InsertKey`.
  ///
  /// # Errors
  ///
  /// Returns an error for a frame past the frame count, which the engine asserts on.
  pub fn insert_key(&mut self, frame: i32, color: u32) -> XrfResult {
    self.require_frame(frame)?;
    self.normalize_keys(false);

    match self.keys.binary_search_by_key(&frame, |key| key.frame) {
      Ok(index) => self.keys[index].color = color,
      Err(index) => self.keys.insert(index, LightAnimKey { frame, color }),
    }

    Ok(())
  }

  /// Removes the key at `frame` and returns whether there was one, as `CLAItem::DeleteKey`; the key at frame 0 always
  /// stays.
  ///
  /// # Errors
  ///
  /// Returns an error for a frame past the frame count, which the engine asserts on.
  pub fn delete_key(&mut self, frame: i32) -> XrfResult<bool> {
    self.require_frame(frame)?;
    self.normalize_keys(false);

    if frame == 0 {
      return Ok(false);
    }

    Ok(match self.keys.binary_search_by_key(&frame, |key| key.frame) {
      Ok(index) => {
        self.keys.remove(index);

        true
      }
      Err(_) => false,
    })
  }

  /// Moves the key at `from` to `to`, replacing a key there, and returns whether there was one, as `CLAItem::MoveKey`.
  ///
  /// A move onto its own frame changes nothing, where the engine would erase the key.
  ///
  /// # Errors
  ///
  /// Returns an error for either frame past the frame count, which the engine asserts on.
  pub fn move_key(&mut self, from: i32, to: i32) -> XrfResult<bool> {
    self.require_frame(from)?;
    self.require_frame(to)?;
    self.normalize_keys(false);

    let Ok(index) = self.keys.binary_search_by_key(&from, |key| key.frame) else {
      return Ok(false);
    };

    if from != to {
      let color: u32 = self.keys.remove(index).color;

      self.insert_key(to, color)?;
    }

    Ok(true)
  }

  /// Changes the frame count, as `CLAItem::Resize`.
  ///
  /// Growing moves a key at the old last frame to the new one; shrinking drops every key from the new frame count on.
  ///
  /// # Errors
  ///
  /// Returns an error for a frame count of zero, which the engine refuses.
  pub fn resize(&mut self, frame_count: u32) -> XrfResult {
    if frame_count == 0 {
      return Err(XrfError::invalid(format!(
        "Light animation '{}' cannot have no frames",
        self.name
      )));
    }

    let previous: u32 = self.frame_count;

    self.normalize_keys(false);

    if frame_count > previous {
      self.frame_count = frame_count;

      // The engine stores frames as `int`, so a count past `i32` has no last frame to move.
      if let (Ok(from), Ok(to)) = (i32::try_from(previous), i32::try_from(frame_count)) {
        self.move_key(from, to)?;
      }
    } else if frame_count < previous {
      self.keys.retain(|key| i64::from(key.frame) < i64::from(frame_count));
      self.frame_count = frame_count;
    }

    Ok(())
  }

  /// Returns the frame of the last key before `frame`, as `CLAItem::PrevKeyFrame`.
  ///
  /// It is the first key's where none is before, and the last key's for a frame past every key. `None` for no keys.
  pub fn get_previous_key_frame(&self, frame: i32) -> Option<i32> {
    let keys: Vec<LightAnimKey> = self.to_loaded_keys(false);
    let at: usize = keys.partition_point(|key| key.frame < frame);

    match at {
      0 => keys.first(),
      at if at == keys.len() => keys.last(),
      at => keys.get(at - 1),
    }
    .map(|key| key.frame)
  }

  /// Returns the frame of the first key after `frame`, or the last key's where none is, as `CLAItem::NextKeyFrame`.
  ///
  /// `None` for no keys.
  pub fn get_next_key_frame(&self, frame: i32) -> Option<i32> {
    let keys: Vec<LightAnimKey> = self.to_loaded_keys(false);

    keys
      .get(keys.partition_point(|key| key.frame <= frame))
      .or(keys.last())
      .map(|key| key.frame)
  }

  /// Mixes two colours channel by channel in `f32`, as `Fcolor::lerp` and `color_argb_f`.
  fn blend(from: u32, to: u32, blend: f32) -> u32 {
    let remaining: f32 = 1.0 - blend;

    [24, 16, 8, 0].into_iter().fold(0, |color, shift| {
      let start: f32 = Self::get_unit_channel(from >> shift);
      let end: f32 = Self::get_unit_channel(to >> shift);
      let mixed: i32 = ((start * remaining + end * blend) * 255.0).floor() as i32;

      color | ((mixed.clamp(0, 255) as u32) << shift)
    })
  }

  /// Returns one byte of a colour as a channel in `[0, 1]`, as `Fcolor::set`.
  fn get_unit_channel(byte: u32) -> f32 {
    const SCALE: f32 = 1.0 / 255.0;

    SCALE * (byte & 0xFF) as f32
  }

  fn require_frame(&self, frame: i32) -> XrfResult {
    if i64::from(frame) > i64::from(self.frame_count) {
      return Err(XrfError::invalid(format!(
        "Frame {frame} is past the {} frames of light animation '{}'",
        self.frame_count, self.name
      )));
    }

    Ok(())
  }
}
