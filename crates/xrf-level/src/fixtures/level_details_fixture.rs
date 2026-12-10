use xrf_math::Vector3d;
use xrf_testing::SyntheticNoise;

use crate::{DetailModel, DetailVertex, LevelDetailsFile, LevelDetailsHeader, LevelDetailsSlot};

/// A square detail grid centred on the origin, its corners planting grass over a floor at height zero.
#[derive(Clone, Copy)]
pub struct LevelDetailsFixture {
  /// Slots a side.
  pub side: u32,
}

impl LevelDetailsFixture {
  /// Objects the library holds, as a level's grass and debris do.
  const OBJECTS: u8 = 12;

  /// The packed base height of -1 m (`(-1 + 200) / 0.2`) and height of 2 m (`2 / 0.1`).
  const HEIGHTS: u32 = 995 | (20 << 12);

  /// The grid, no slot repeating its neighbour.
  pub fn render(&self) -> LevelDetailsFile {
    LevelDetailsFile {
      header: LevelDetailsHeader {
        version: LevelDetailsFile::CURRENT_VERSION,
        object_count: u32::from(Self::OBJECTS),
        offset_x: (self.side / 2).cast_signed(),
        offset_z: (self.side / 2).cast_signed(),
        size_x: self.side,
        size_z: self.side,
      },
      objects: (0..Self::OBJECTS).map(Self::render_object).collect(),
      slots: (0..self.side * self.side).map(Self::render_slot).collect(),
    }
  }

  /// One object of the library: an upright blade of four vertices.
  fn render_object(index: u8) -> DetailModel {
    let corner = |x: f32, y: f32| DetailVertex {
      position: Vector3d::new(x, y, 0.0),
      u: x,
      v: y,
    };

    DetailModel {
      shader: String::from("details\\blend"),
      texture: format!("detail\\detail_grass_{index}"),
      flags: 0,
      min_scale: 0.5,
      max_scale: 1.5,
      vertices: vec![corner(0.0, 0.0), corner(1.0, 0.0), corner(0.0, 1.0), corner(1.0, 1.0)],
      indices: vec![0, 1, 2, 2, 1, 3],
    }
  }

  /// The slot at `cell`: a metre below the floor and two metres tall, as the detail compiler fits it to the ground,
  /// each corner planting one of the objects or nothing, under hashed densities and light.
  fn render_slot(cell: u32) -> [u32; LevelDetailsSlot::WORDS] {
    let hash = |salt: u32| SyntheticNoise::hash(cell ^ salt, cell);
    let words: [u32; LevelDetailsSlot::WORDS] = [(hash(1) & !0xF_FFFF) | Self::HEIGHTS, hash(2), hash(3), hash(4)];

    (0..LevelDetailsSlot::CORNERS).fold(words, |words, corner| {
      let pick: u8 = ((hash(corner as u32 + 5) >> 24) % (u32::from(Self::OBJECTS) + 4)) as u8;
      let object: u8 = if pick < Self::OBJECTS {
        pick
      } else {
        LevelDetailsSlot::EMPTY_ID
      };

      LevelDetailsSlot::with_object(words, corner, object)
    })
  }
}
