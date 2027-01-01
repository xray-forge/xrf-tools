use serde::{Deserialize, Serialize};

use crate::details::level_details_light::LevelDetailsLight;

/// One cell of a level's detail grid, `DetailSlot` (`Layers/xrRender/DetailFormat.h`), without its densities and light.
///
/// The associated functions read and write a slot's packed words. The first two hold the base height (12 bits), the
/// height (8), the four corners' objects (6 each) and the light (five values of 4, from bit 44). The last two hold the
/// corners' palettes, 16 bits each of four 4-bit densities.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelDetailsSlot {
  /// Objects planted in the four corners, by library index; `None` for a corner planting nothing.
  pub objects: [Option<u8>; 4],
  /// Ground height of the slot, in metres.
  pub base_height: f32,
  /// Height of the planting above the base, in metres.
  pub height: f32,
}

impl LevelDetailsSlot {
  /// Bytes one slot occupies: a packed word and a palette per corner.
  pub const SERIALIZED_SIZE: usize = 16;

  /// `u32` words in one slot: two for the bitfield, then two palettes to a word.
  pub const WORDS: usize = 4;

  /// Corners in a slot, each planting one object.
  pub const CORNERS: usize = 4;

  /// Object id of a corner planting nothing, `DetailSlot::ID_Empty`.
  pub const EMPTY_ID: u8 = 0x3F;

  /// First bit of the first corner's object; each next corner is six bits on.
  const OBJECT_SHIFT: usize = 20;

  /// First bit of the light, `c_dir`; each next value is four bits on.
  const LIGHT_SHIFT: usize = 44;

  /// Metres per unit of the packed base height.
  const BASE_STEP: f32 = 0.2;

  /// Base height of a packed zero, in metres.
  const BASE_ORIGIN: f32 = -200.0;

  /// Metres per unit of the packed height.
  const HEIGHT_STEP: f32 = 0.1;

  /// Decodes a slot from its words.
  pub fn of(words: &[u32; Self::WORDS]) -> Self {
    let word: u64 = Self::get_bitfield(words);

    Self {
      objects: std::array::from_fn(|corner| Self::get_object(words, corner)),
      base_height: Self::BASE_ORIGIN + (word & 0xFFF) as f32 * Self::BASE_STEP,
      height: ((word >> 12) & 0xFF) as f32 * Self::HEIGHT_STEP,
    }
  }

  /// Returns whether any corner plants an object.
  pub fn is_planted(&self) -> bool {
    self.objects.iter().any(Option::is_some)
  }

  /// Returns the library index of a corner's object; `None` for a corner planting nothing.
  ///
  /// # Panics
  ///
  /// Panics in debug builds for a corner past [`Self::CORNERS`].
  pub fn get_object(words: &[u32; Self::WORDS], corner: usize) -> Option<u8> {
    debug_assert!(corner < Self::CORNERS, "a slot has four corners, not {corner}");

    let id: u8 = ((Self::get_bitfield(words) >> (Self::OBJECT_SHIFT + 6 * corner)) & 0x3F) as u8;

    (id != Self::EMPTY_ID).then_some(id)
  }

  /// Returns `words` with `object` planted in `corner`, [`Self::EMPTY_ID`] for none, as `DetailSlot::w_id` writes it.
  ///
  /// # Panics
  ///
  /// Panics in debug builds for a corner past [`Self::CORNERS`].
  pub fn with_object(words: [u32; Self::WORDS], corner: usize, object: u8) -> [u32; Self::WORDS] {
    debug_assert!(corner < Self::CORNERS, "a slot has four corners, not {corner}");

    let shift: usize = Self::OBJECT_SHIFT + 6 * corner;
    let word: u64 = (Self::get_bitfield(&words) & !(0x3F << shift)) | (u64::from(object & 0x3F) << shift);

    Self::with_bitfield(words, word)
  }

  /// Returns the densities of a corner's object at the slot's four corners, each four bits.
  ///
  /// # Panics
  ///
  /// Panics in debug builds for a corner past [`Self::CORNERS`].
  pub fn get_densities(words: &[u32; Self::WORDS], corner: usize) -> [u8; Self::CORNERS] {
    debug_assert!(corner < Self::CORNERS, "a slot has four corners, not {corner}");

    let palette: u32 = words[2 + corner / 2] >> (16 * (corner % 2));

    std::array::from_fn(|value| ((palette >> (4 * value)) & 0xF) as u8)
  }

  /// Returns whether any of a corner's four densities is above zero.
  ///
  /// # Panics
  ///
  /// Panics in debug builds for a corner past [`Self::CORNERS`].
  pub fn has_density(words: &[u32; Self::WORDS], corner: usize) -> bool {
    debug_assert!(corner < Self::CORNERS, "a slot has four corners, not {corner}");

    Self::get_densities(words, corner) != [0; Self::CORNERS]
  }

  /// Returns `words` with every corner of zero densities planting nothing, as the detail lighter leaves a slot
  /// (`process_pallete`).
  pub fn with_bare_corners_cleared(words: [u32; Self::WORDS]) -> [u32; Self::WORDS] {
    (0..Self::CORNERS).fold(words, |words, corner| {
      if Self::has_density(&words, corner) {
        words
      } else {
        Self::with_object(words, corner, Self::EMPTY_ID)
      }
    })
  }

  /// Returns a slot's light.
  pub fn get_light(words: &[u32; Self::WORDS]) -> LevelDetailsLight {
    let word: u64 = Self::get_bitfield(words);

    LevelDetailsLight::from_values(std::array::from_fn(|value| {
      ((word >> (Self::LIGHT_SHIFT + 4 * value)) & 0xF) as u8
    }))
  }

  /// Returns `words` with `light` in place of their own.
  pub fn with_light(words: [u32; Self::WORDS], light: LevelDetailsLight) -> [u32; Self::WORDS] {
    let word: u64 = light.get_values().iter().enumerate().fold(
      Self::get_bitfield(&words) & ((1 << Self::LIGHT_SHIFT) - 1),
      |word, (index, value)| word | (u64::from(*value) << (Self::LIGHT_SHIFT + 4 * index)),
    );

    Self::with_bitfield(words, word)
  }

  /// Returns the slot's first two words as the 64-bit field they pack.
  fn get_bitfield(words: &[u32; Self::WORDS]) -> u64 {
    u64::from(words[0]) | (u64::from(words[1]) << 32)
  }

  fn with_bitfield(words: [u32; Self::WORDS], word: u64) -> [u32; Self::WORDS] {
    [word as u32, (word >> 32) as u32, words[2], words[3]]
  }
}
