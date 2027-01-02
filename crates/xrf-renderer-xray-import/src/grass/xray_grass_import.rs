use std::ops::RangeInclusive;

use xray_level::{
  DETAIL_SLOT_METERS, DetailModel, LevelCformFace, LevelCformGeometry, LevelDetailsFile, LevelDetailsHeader,
  LevelDetailsLight, LevelDetailsSlot,
};
use xrf_job::parallel::prelude::*;
use xrf_math::glam::{Vec2, Vec3};
use xrf_renderer_contract::{
  RenderGrassLayer, RenderGrassLight, RenderGrassModel, RenderGrassSlot, RenderLevelGrass, StaticVertex,
};
use xrf_visual::{convert_vector, reverse_triangle_winding};

use crate::grass::grass_bins::GrassBins;
use crate::grass::grass_slot_box::GrassSlotBox;
use crate::grass::grass_slot_hit::GrassSlotHit;

// The stored slots are of the size of the contract's, and their light is counted in the same steps.
const _: () = assert!(DETAIL_SLOT_METERS == RenderLevelGrass::SLOT_METERS);
const _: () = assert!(LevelDetailsLight::MAXIMUM == RenderGrassSlot::FULL);

/// Imports a level's grass: its detail models and planted slots.
///
/// Each slot lists the collision triangles its tufts are cast down onto, chosen by the box query of
/// `CDetailManager::cache_Decompress`. A slot with no triangle under it is left out.
pub struct XrayGrassImport<'a> {
  details: &'a LevelDetailsFile,
  cutoffs: &'a [f32],
  collision: &'a LevelCformGeometry,
  is_passable: &'a (dyn Fn(u16) -> bool + Sync),
}

impl<'a> XrayGrassImport<'a> {
  /// Margin added to each side of a triangle's footprint, in metres, to cover the growth of the slot boxes.
  const FOOTPRINT_MARGIN: f32 = 0.01;

  /// Triangles per job, which splits a level's half a million into a few hundred jobs.
  const BIN_BLOCK: usize = 4096;

  /// Marker of a triangle without an index yet.
  const UNASSIGNED: u32 = u32::MAX;

  /// Shares of a model's stored scale range that it is planted at, as `cache_Decompress` narrows it.
  const MIN_SCALE_SHARE: f32 = 0.5;
  const MAX_SCALE_SHARE: f32 = 0.9;

  /// Creates an importer of `details`, whose models are cut out below `cutoffs`, one a model; a model past them has
  /// every texel drawn.
  ///
  /// `is_passable` returns whether plantings fall through a game material, given its id (`flPassable`).
  pub fn new(
    details: &'a LevelDetailsFile,
    cutoffs: &'a [f32],
    collision: &'a LevelCformGeometry,
    is_passable: &'a (dyn Fn(u16) -> bool + Sync),
  ) -> Self {
    Self {
      details,
      cutoffs,
      collision,
      is_passable,
    }
  }

  /// Imports every model, and each planted slot with the triangles under it.
  pub fn import(&self) -> RenderLevelGrass {
    let header: &LevelDetailsHeader = &self.details.header;
    let mut bins: GrassBins = self.bin();
    let triangles: Vec<[Vec3; 3]> = self.gather_triangles(&mut bins.faces);
    let mut slots: Vec<RenderGrassSlot> = Vec::with_capacity(bins.count_filled());
    let mut cells: Vec<u32> = vec![0; bins.starts.len() - 1];

    for (cell, [start, end]) in bins.starts.array_windows::<2>().enumerate() {
      if start == end {
        continue;
      }

      // A cell with a bin always has a stored slot.
      let Some(stored) = self.details.get_stored_slot(cell) else {
        continue;
      };

      slots.push(Self::import_slot(stored, *start, *end));
      cells[cell] = slots.len() as u32;
    }

    RenderLevelGrass {
      size_x: header.size_x,
      size_z: header.size_z,
      offset_x: header.offset_x,
      offset_z: header.size_z.cast_signed().wrapping_sub(header.offset_z),
      cells: Self::reverse_rows(&cells, header.size_x),
      slots,
      slot_triangles: bins.faces,
      triangles,
      models: self
        .details
        .objects
        .iter()
        .enumerate()
        .map(|(index, model)| Self::import_model(model, self.cutoffs.get(index).copied().unwrap_or_default()))
        .collect(),
    }
  }

  /// Converts the slot stored in `words`, whose triangles are the entries `start..end`.
  fn import_slot(words: &[u32; LevelDetailsSlot::WORDS], start: u32, end: u32) -> RenderGrassSlot {
    let slot: LevelDetailsSlot = LevelDetailsSlot::of(words);
    let light: LevelDetailsLight = LevelDetailsSlot::get_light(words);

    RenderGrassSlot::new(
      slot.base_height,
      slot.height,
      std::array::from_fn(|corner| {
        slot.objects[corner].map(|model| RenderGrassLayer {
          model,
          densities: Self::reverse_corner_rows(LevelDetailsSlot::get_densities(words, corner)),
        })
      }),
      RenderGrassLight {
        sun: light.sun,
        sky_visibility: light.hemi,
        red: light.red,
        green: light.green,
        blue: light.blue,
      },
      start..end,
    )
  }

  /// Returns the cells of a grid `size_x` wide with its rows in the renderer's order, whose `z` runs the other way.
  fn reverse_rows(cells: &[u32], size_x: u32) -> Vec<u32> {
    cells.rchunks(size_x.max(1) as usize).flatten().copied().collect()
  }

  /// Returns a slot's corner densities with its two rows in the renderer's order.
  fn reverse_corner_rows([first, second, third, fourth]: [u8; 4]) -> [u8; 4] {
    [third, fourth, first, second]
  }

  /// Converts a model to the renderer's space and winding.
  fn import_model(model: &DetailModel, cutoff: f32) -> RenderGrassModel {
    let mut indices: Vec<u32> = model.indices.iter().map(|index| u32::from(*index)).collect();

    reverse_triangle_winding(&mut indices);

    RenderGrassModel {
      texture: model.texture.clone(),
      cutoff,
      is_waving: model.is_waving(),
      min_scale: model.min_scale * Self::MIN_SCALE_SHARE,
      max_scale: model.max_scale * Self::MAX_SCALE_SHARE,
      vertices: model
        .vertices
        .iter()
        .map(|vertex| StaticVertex {
          position: Vec3::from(convert_vector(&vertex.position)),
          uv: Vec2::new(vertex.u, vertex.v),
        })
        .collect(),
      indices,
    }
  }

  /// Returns the triangles that `faces` name, in the renderer's space and winding, in order of first use, and replaces
  /// each face by its triangle's index.
  fn gather_triangles(&self, faces: &mut [u32]) -> Vec<[Vec3; 3]> {
    let mut triangles: Vec<[Vec3; 3]> = Vec::new();
    let mut assigned: Vec<u32> = vec![Self::UNASSIGNED; self.collision.get_faces().len()];

    for face in faces {
      let index: &mut u32 = &mut assigned[*face as usize];

      if *index == Self::UNASSIGNED {
        let mut corners: [Vec3; 3] = self
          .collision
          .get_triangle(&self.collision.get_faces()[*face as usize])
          .map(|corner| Vec3::from(convert_vector(&corner)));

        reverse_triangle_winding(&mut corners);
        *index = triangles.len() as u32;
        triangles.push(corners);
      }

      *face = *index;
    }

    triangles
  }

  /// Finds the triangles of each cell by walking every solid triangle over the cells of its footprint.
  ///
  /// Blocks of triangles are tested on the job pool. Each cell still lists its triangles in triangle order.
  fn bin(&self) -> GrassBins {
    let boxes: Vec<Option<GrassSlotBox>> = self.list_planted_boxes();
    let hits: Vec<Vec<GrassSlotHit>> = self
      .collision
      .get_faces()
      .par_chunks(Self::BIN_BLOCK)
      .enumerate()
      .map(|(block, faces)| self.list_hits(&boxes, block * Self::BIN_BLOCK, faces))
      .collect();

    GrassBins::of(boxes.len(), &hits)
  }

  /// Returns the planted cells that each of `faces` overlaps, in order; `first` is the index of the first face.
  fn list_hits(&self, boxes: &[Option<GrassSlotBox>], first: usize, faces: &[LevelCformFace]) -> Vec<GrassSlotHit> {
    let header: &LevelDetailsHeader = &self.details.header;
    let size_x: i64 = i64::from(header.size_x);
    let mut hits: Vec<GrassSlotHit> = Vec::new();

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
            hits.push(GrassSlotHit {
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
  fn list_planted_boxes(&self) -> Vec<Option<GrassSlotBox>> {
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

          GrassSlotBox::of(x, z, slot.base_height, slot.height)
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
}
