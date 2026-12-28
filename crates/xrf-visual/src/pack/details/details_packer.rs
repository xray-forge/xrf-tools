use std::ops::RangeInclusive;

use xray_level::{
  DETAIL_SLOT_METERS, DetailModel, LevelCformFace, LevelCformGeometry, LevelDetailsFile, LevelDetailsHeader,
  LevelDetailsSlot,
};
use xrf_job::parallel::prelude::*;
use xrf_math::{Aabb, Vector3d};

use crate::data::details::details_description::DetailsDescription;
use crate::data::details::details_model::DetailsModel;
use crate::pack::buffer::visual_buffer_builder::VisualBufferBuilder;
use crate::pack::details::details_package::DetailsPackage;
use crate::pack::details::details_slot_box::DetailsSlotBox;
use crate::pack::visual_conversion::{convert_vector, reverse_triangle_winding};

/// Packs a level's grass: its detail models and planted slots.
///
/// Each slot lists the collision triangles its planting is cast down onto, chosen by the box query of
/// `CDetailManager::cache_Decompress`.
pub struct DetailsPacker<'a> {
  details: &'a LevelDetailsFile,
  collision: &'a LevelCformGeometry,
  is_passable: &'a (dyn Fn(u16) -> bool + Sync),
}

impl<'a> DetailsPacker<'a> {
  /// `u32` words per packed slot: its stored words, then the first entry and length of its bin.
  const SLOT_WORDS: usize = LevelDetailsSlot::WORDS + 2;

  /// Margin added to each side of a triangle's footprint, in metres, to cover the growth of the slot boxes.
  const FOOTPRINT_MARGIN: f32 = 0.01;

  /// Triangles per job, which splits a level's half a million into a few hundred jobs.
  const BIN_BLOCK: usize = 4096;

  /// Marker of a triangle that is not packed yet.
  const UNPACKED: u32 = u32::MAX;

  /// Creates a packer; `is_passable` returns whether plantings fall through a game material, given its id
  /// (`flPassable`).
  pub fn new(
    details: &'a LevelDetailsFile,
    collision: &'a LevelCformGeometry,
    is_passable: &'a (dyn Fn(u16) -> bool + Sync),
  ) -> Self {
    Self {
      details,
      collision,
      is_passable,
    }
  }

  /// Packs every model, and each planted slot with the triangles under it.
  pub fn pack(&self) -> DetailsPackage {
    let header: &LevelDetailsHeader = &self.details.header;
    let DetailsBins { starts, mut faces } = self.bin();

    let mut triangles: Vec<f32> = Vec::new();
    let mut numbers: Vec<u32> = vec![Self::UNPACKED; self.collision.get_faces().len()];
    let mut records: Vec<u32> = Vec::new();
    let mut grid: Vec<u32> = vec![0; starts.len() - 1];

    // Replaces each face of a bin by its packed triangle, numbered in order of first use.
    for face in &mut faces {
      let number: &mut u32 = &mut numbers[*face as usize];

      if *number == Self::UNPACKED {
        *number = (triangles.len() / DetailsDescription::TRIANGLE_FLOATS) as u32;
        triangles.extend(self.to_renderer_triangle(*face).as_flattened());
      }

      *face = *number;
    }

    for (cell, bounds) in starts.array_windows::<2>().enumerate() {
      let [start, end]: [u32; 2] = *bounds;

      if start == end {
        continue;
      }

      // A cell with a bin always has a stored slot; skipping one would misalign every later record.
      let stored: Option<&[u32; LevelDetailsSlot::WORDS]> = self.details.get_stored_slot(cell);

      debug_assert!(stored.is_some(), "a binned cell {cell} holds a slot");

      let Some(stored) = stored else {
        continue;
      };

      records.extend_from_slice(stored);
      records.extend([start, end - start]);
      grid[cell] = (records.len() / Self::SLOT_WORDS) as u32;
    }

    debug_assert_eq!(
      grid.len() as u64,
      u64::from(header.size_x) * u64::from(header.size_z),
      "a grid holds a cell a slot"
    );

    let mut builder: VisualBufferBuilder = VisualBufferBuilder::new();
    let models: Vec<DetailsModel> = self
      .details
      .objects
      .iter()
      .map(|model| Self::pack_model(model, &mut builder))
      .collect();
    let grid_section = builder.push_u32_section(&grid);
    let slots_section = builder.push_u32_section(&records);
    let bins_section = builder.push_u32_section(&faces);
    let triangles_section = builder.push_f32_section(&triangles);

    DetailsPackage {
      description: DetailsDescription {
        bins: bins_section,
        buffer_length: builder.length(),
        grid: grid_section,
        models,
        offset_x: header.offset_x,
        offset_z: header.offset_z,
        size_x: header.size_x,
        size_z: header.size_z,
        slot_count: (records.len() / Self::SLOT_WORDS) as u32,
        slots: slots_section,
        triangles: triangles_section,
      },
      buffer: builder.into_buffer(),
    }
  }

  /// Finds the triangles of each cell by walking every solid triangle over the cells of its footprint.
  ///
  /// Blocks of triangles are tested on the job pool. Each cell still lists its triangles in triangle order.
  fn bin(&self) -> DetailsBins {
    let boxes: Vec<Option<DetailsSlotBox>> = self.list_planted_boxes();
    let hits: Vec<Vec<DetailsSlotHit>> = self
      .collision
      .get_faces()
      .par_chunks(Self::BIN_BLOCK)
      .enumerate()
      .map(|(block, faces)| self.list_hits(&boxes, block * Self::BIN_BLOCK, faces))
      .collect();

    DetailsBins::of(boxes.len(), &hits)
  }

  /// Returns the planted cells that each of `faces` overlaps, in order; `first` is the index of the first face.
  fn list_hits(&self, boxes: &[Option<DetailsSlotBox>], first: usize, faces: &[LevelCformFace]) -> Vec<DetailsSlotHit> {
    let header: &LevelDetailsHeader = &self.details.header;
    let size_x: i64 = i64::from(header.size_x);
    let mut hits: Vec<DetailsSlotHit> = Vec::new();

    for (index, face) in (first..).zip(faces) {
      if (self.is_passable)(face.material) {
        continue;
      }

      let triangle: [[f32; 3]; 3] = self.to_engine_triangle(face);

      if !triangle.as_flattened().iter().all(|value| value.is_finite()) {
        continue;
      }

      let columns: RangeInclusive<i64> =
        Self::get_cell_span(triangle.map(|corner| corner[0]), header.offset_x, header.size_x);
      let rows: RangeInclusive<i64> =
        Self::get_cell_span(triangle.map(|corner| corner[2]), header.offset_z, header.size_z);

      for z in rows {
        for x in columns.clone() {
          let cell: usize = (z * size_x + x) as usize;

          if boxes[cell].is_some_and(|slot| slot.overlaps(&triangle)) {
            hits.push(DetailsSlotHit {
              cell,
              face: index as u32,
            });
          }
        }
      }
    }

    hits
  }

  /// Returns the slot box of each cell, or `None` for a cell that plants nothing.
  fn list_planted_boxes(&self) -> Vec<Option<DetailsSlotBox>> {
    let header: &LevelDetailsHeader = &self.details.header;
    let size_x: usize = header.size_x as usize;

    self
      .details
      .iter_slots()
      .enumerate()
      .map(|(cell, slot)| {
        slot.is_planted().then(|| {
          // Inverse of `CDetailManager::QueryDB`: the world slot of a cell.
          let column: i64 = i64::try_from(cell % size_x).expect("a column lies within the grid");
          let row: i64 = i64::try_from(cell / size_x).expect("a row lies within the grid");
          let x: i32 = (column - i64::from(header.offset_x)) as i32;
          let z: i32 = (row - i64::from(header.offset_z)) as i32;

          DetailsSlotBox::of(x, z, slot.base_height, slot.height)
        })
      })
      .collect()
  }

  /// Returns the grid cells along one axis that a triangle touches with its margin, clamped to the grid; empty outside
  /// it.
  ///
  /// The values must be finite.
  fn get_cell_span(values: [f32; 3], offset: i32, size: u32) -> RangeInclusive<i64> {
    let minimum: f32 = values[0].min(values[1]).min(values[2]);
    let maximum: f32 = values[0].max(values[1]).max(values[2]);
    // Saturating casts, so a span beyond `i64` is still clamped to the grid.
    let to_cell = |value: f32| ((value / DETAIL_SLOT_METERS).floor() as i64).saturating_add(i64::from(offset));

    to_cell(minimum - Self::FOOTPRINT_MARGIN).max(0)
      ..=to_cell(maximum + Self::FOOTPRINT_MARGIN).min(i64::from(size) - 1)
  }

  /// Returns a face's corners in engine space and winding, as the slot boxes need them.
  fn to_engine_triangle(&self, face: &LevelCformFace) -> [[f32; 3]; 3] {
    self
      .collision
      .get_triangle(face)
      .map(|corner| [corner.x, corner.y, corner.z])
  }

  /// Returns a face's corners in renderer space and winding, as the planting rays need them.
  fn to_renderer_triangle(&self, face: u32) -> [[f32; 3]; 3] {
    let mut corners: [[f32; 3]; 3] = self
      .collision
      .get_triangle(&self.collision.get_faces()[face as usize])
      .map(|corner| {
        let converted: Vector3d = convert_vector(&corner);

        [converted.x, converted.y, converted.z]
      });

    reverse_triangle_winding(&mut corners);

    corners
  }

  fn pack_model(model: &DetailModel, builder: &mut VisualBufferBuilder) -> DetailsModel {
    let bounds: Aabb = model.get_bounds().unwrap_or(Aabb {
      min: Vector3d::ZERO,
      max: Vector3d::ZERO,
    });

    let mut positions: Vec<f32> = Vec::with_capacity(model.vertices.len() * 3);
    let mut uvs: Vec<f32> = Vec::with_capacity(model.vertices.len() * 2);

    for vertex in &model.vertices {
      let converted: Vector3d = convert_vector(&vertex.position);

      positions.extend([converted.x, converted.y, converted.z]);
      uvs.extend([vertex.u, vertex.v]);
    }

    let mut indices: Vec<u16> = model.indices.clone();

    reverse_triangle_winding(&mut indices);

    DetailsModel {
      height: bounds.get_size().y,
      indices: builder.push_u16_section(&indices),
      is_waving: model.is_waving(),
      max_scale: model.max_scale,
      min_scale: model.min_scale,
      positions: builder.push_f32_section(&positions),
      radius: bounds.get_bounding_sphere().radius,
      texture: model.texture.clone(),
      uvs: builder.push_f32_section(&uvs),
    }
  }
}

/// Overlap of a planted cell and a collision triangle.
struct DetailsSlotHit {
  cell: usize,
  face: u32,
}

/// Collision triangles of every cell, stored in one run.
struct DetailsBins {
  /// Start of each cell's triangles in `faces`, followed by the end of the last cell's.
  starts: Vec<u32>,
  faces: Vec<u32>,
}

impl DetailsBins {
  /// Groups the hits of every block by cell, keeping their order within a cell.
  fn of(cells: usize, blocks: &[Vec<DetailsSlotHit>]) -> Self {
    let mut starts: Vec<u32> = vec![0; cells + 1];

    for hit in blocks.iter().flatten() {
      starts[hit.cell + 1] += 1;
    }

    let mut total: u32 = 0;

    for start in &mut starts {
      total += *start;
      *start = total;
    }

    let mut next: Vec<u32> = starts.clone();
    let mut faces: Vec<u32> = vec![0; total as usize];

    for hit in blocks.iter().flatten() {
      let at: &mut u32 = &mut next[hit.cell];

      faces[*at as usize] = hit.face;
      *at += 1;
    }

    Self { starts, faces }
  }
}
