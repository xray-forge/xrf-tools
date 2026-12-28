use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_bytes::FormatWidth;
use xrf_error::XrfResult;
use xrf_math::{Aabb, Sphere, Vector3d};

use crate::tool::wallmark::editable_wallmark_bounds::EditableWallmarkBounds;
use crate::tool::wallmark::editable_wallmark_items::EditableWallmarkItems;
use crate::tool::wallmark::editable_wallmark_vertex::EditableWallmarkVertex;

/// Decal of the wall mark tool, `ESceneWallmarkTool::wallmark`: a lit triangle fan cut out of the geometry it was shot
/// at.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableWallmark {
  /// [`Self::SELECTED`] or none; the editor toggles it as the decal is picked.
  pub flags: u8,
  /// Box around the fan, grown by `EPS_L`, for picking in the editor.
  pub bbox: Aabb,
  /// Sphere around the fan, for culling.
  pub bounds: Sphere,
  /// Size and turn the decal was shot with, for information only; an older part stores none and reads as 1.
  pub width: f32,
  pub height: f32,
  pub rotation: f32,
  pub vertices: Vec<EditableWallmarkVertex>,
}

impl EditableWallmark {
  /// Size in bytes of a version 3 decal before its vertices: flags, box, sphere and vertex count. Version 4 adds three
  /// floats.
  pub const OLD_FIXED_SIZE: u64 = 1 + 24 + 16 + 4;

  /// `flSelected`, set on a new decal by `AddWallmark`.
  pub const SELECTED: u8 = 1;

  /// `MAX_WALLMARK_VERTEX_COUNT`; the editor drops a larger decal on load.
  pub const MAX_VERTICES: usize = 512;

  /// Growth of the box past the fan, `EPS_L`.
  pub const BOX_GROWTH: f32 = 0.001;

  /// Computes a fan's bounds as `AddWallmark` does: the sphere around its box, then the box grown by
  /// [`Self::BOX_GROWTH`]. Returns `None` for no vertices.
  pub fn get_bounds(vertices: &[EditableWallmarkVertex]) -> Option<EditableWallmarkBounds> {
    let fan: Aabb = Aabb::from_points(vertices.iter().map(|vertex| vertex.position))?;
    let growth: Vector3d = Vector3d::new(Self::BOX_GROWTH, Self::BOX_GROWTH, Self::BOX_GROWTH);

    Some(EditableWallmarkBounds {
      bbox: Aabb {
        min: &fan.min - &growth,
        max: &fan.max + &growth,
      },
      bounds: fan.get_bounding_sphere(),
    })
  }

  /// Reads one decal of a slot; `items` tells whether its size and turn are stored.
  pub(crate) fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>, items: EditableWallmarkItems) -> XrfResult<Self> {
    let flags: u8 = reader.read_u8()?;
    let bbox: Aabb = reader.read_xr()?;
    let bounds: Sphere = reader.read_xr()?;
    let [width, height, rotation] = match items {
      EditableWallmarkItems::Current => [reader.read_f32()?, reader.read_f32()?, reader.read_f32()?],
      EditableWallmarkItems::Old => [1.0; 3],
    };
    let count: u32 = reader.read_u32()?;
    let mut vertices: Vec<EditableWallmarkVertex> = reader.reserve_declared(
      count.into(),
      EditableWallmarkVertex::SERIALIZED_SIZE,
      "wall mark vertices",
    )?;

    for _ in 0..count {
      vertices.push(EditableWallmarkVertex::read::<D>(reader)?);
    }

    Ok(Self {
      flags,
      bbox,
      bounds,
      width,
      height,
      rotation,
      vertices,
    })
  }

  /// Writes the decal as `SaveStream` does.
  pub(crate) fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_u8(self.flags)?;
    writer.write_xr(&self.bbox)?;
    writer.write_xr(&self.bounds)?;
    writer.write_f32(self.width)?;
    writer.write_f32(self.height)?;
    writer.write_f32(self.rotation)?;
    writer.write_u32(u32::narrow(self.vertices.len(), "wall mark vertices")?)?;

    for vertex in &self.vertices {
      vertex.write(writer)?;
    }

    Ok(())
  }
}
