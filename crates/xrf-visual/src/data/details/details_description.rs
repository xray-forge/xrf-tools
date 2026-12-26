use crate::data::details::details_model::DetailsModel;
use crate::data::visual::geometry::visual_section::VisualSection;

/// Packed grass of a level, without the buffer itself.
#[derive(Clone, Debug, PartialEq)]
pub struct DetailsDescription {
  /// Grid size in slots. Cell `(x, z)` is world slot `(x - offset_x, z - offset_z)`.
  pub size_x: u32,
  pub size_z: u32,
  pub offset_x: i32,
  pub offset_z: i32,
  pub models: Vec<DetailsModel>,
  /// One `u32` per cell, at `z * size_x + x`: the index of its planted slot plus one, or zero for a cell that plants
  /// nothing.
  pub grid: VisualSection,
  /// Six `u32` per planted slot: its sixteen stored bytes as four words, then the first entry and the length of its
  /// triangle bin.
  pub slots: VisualSection,
  pub slot_count: u32,
  /// One `u32` per entry: an index into the triangles.
  pub bins: VisualSection,
  /// Nine floats per triangle: its corners in renderer space and winding. Passable triangles are left out.
  pub triangles: VisualSection,
  pub buffer_length: u32,
}

impl DetailsDescription {
  /// Bytes per bin entry.
  pub const BIN_ENTRY_BYTES: u32 = 4;

  /// Floats per triangle.
  pub const TRIANGLE_FLOATS: usize = 9;

  /// Bytes per triangle.
  pub const TRIANGLE_BYTES: u32 = (Self::TRIANGLE_FLOATS * size_of::<f32>()) as u32;

  /// Returns the number of entries in all bins.
  pub fn get_bin_length(&self) -> u32 {
    self.bins.byte_length / Self::BIN_ENTRY_BYTES
  }

  /// Returns the number of triangles that plantings are cast onto.
  pub fn get_triangle_count(&self) -> u32 {
    self.triangles.byte_length / Self::TRIANGLE_BYTES
  }
}
