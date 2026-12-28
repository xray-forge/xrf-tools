use xray_chunk::{ChunkDataSource, ChunkReader};
use xrf_collections::BTreeSet;
use xrf_error::XrfResult;

use crate::cform::level_cform_face::LevelCformFace;
use crate::cform::level_cform_file::LevelCformHeader;
use crate::cform::level_cform_geometry::LevelCformGeometry;

/// Game materials used by a collision form's faces, by their `gamemtl.xr` ids, which the engine resolves on load
/// (`CLevel::Load_GameSpecific_CFORM`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LevelCformMaterials {
  ids: BTreeSet<u16>,
}

impl LevelCformMaterials {
  /// Number of material ids a face can name.
  const IDS: usize = LevelCformFace::MATERIAL_MASK as usize + 1;

  /// Reads the payload after a header, keeping only the material of each face.
  ///
  /// Faces mark a table of every id, which is cheaper than a set lookup for each of millions of faces.
  ///
  /// # Errors
  ///
  /// Returns an error when the payload holds fewer vertices or faces than the header counts.
  pub fn read_from_chunk<D: ChunkDataSource>(
    reader: &mut ChunkReader<D>,
    header: &LevelCformHeader,
  ) -> XrfResult<Self> {
    reader.skip_bytes(header.vertex_count as usize * LevelCformGeometry::VERTEX_SIZE)?;

    let named: Box<[bool; Self::IDS]> =
      reader.read_with(header.face_count as usize * LevelCformFace::SERIALIZED_SIZE, |faces| {
        let mut named: Box<[bool; Self::IDS]> = Box::new([false; Self::IDS]);

        for face in faces.as_chunks::<{ LevelCformFace::SERIALIZED_SIZE }>().0 {
          named[usize::from(LevelCformFace::read_material(face))] = true;
        }

        named
      })?;

    let ids: BTreeSet<u16> = (0..=LevelCformFace::MATERIAL_MASK as u16)
      .filter(|&id| named[usize::from(id)])
      .collect();

    Ok(Self { ids })
  }

  /// Returns every material id a face names, ascending.
  pub fn get_ids(&self) -> &BTreeSet<u16> {
    &self.ids
  }
}
