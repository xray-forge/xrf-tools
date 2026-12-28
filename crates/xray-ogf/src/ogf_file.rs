use std::path::Path;

use xray_chunk::{ChunkDataSource, ChunkReader};
use xray_skeleton::SkeletonMotionBank;
use xrf_error::XrfResult;
use xrf_fs::{File, open_file};

use crate::chunks::level::ogf_children_link_chunk::OgfChildrenLinkChunk;
use crate::chunks::level::ogf_fastpath_chunk::OgfFastpathChunk;
use crate::chunks::level::ogf_geometry_container_chunk::OgfGeometryContainerChunk;
use crate::chunks::level::ogf_lod_definition_chunk::OgfLodDefinitionChunk;
use crate::chunks::level::ogf_swi_container_chunk::OgfSwiContainerChunk;
use crate::chunks::level::ogf_tree_definition_chunk::OgfTreeDefinitionChunk;
use crate::chunks::mesh::ogf_children_chunk::OgfChildrenChunk;
use crate::chunks::mesh::ogf_collision_indices_chunk::OgfCollisionIndicesChunk;
use crate::chunks::mesh::ogf_collision_vertices_chunk::OgfCollisionVerticesChunk;
use crate::chunks::mesh::ogf_swi_data_chunk::OgfSwiDataChunk;
use crate::chunks::skeleton::ogf_bones_chunk::OgfBonesChunk;
use crate::chunks::skeleton::ogf_ik_data_chunk::OgfIkDataChunk;
use crate::chunks::skeleton::ogf_kinematics_chunk::OgfKinematicsChunk;
use crate::chunks::skeleton::ogf_lods_chunk::OgfLodsChunk;
use crate::chunks::skeleton::ogf_user_data_chunk::OgfUserDataChunk;
use crate::chunks::visual::ogf_description_chunk::OgfDescriptionChunk;
use crate::chunks::visual::ogf_header_chunk::OgfHeaderChunk;
use crate::chunks::visual::ogf_texture_chunk::OgfTextureChunk;
use crate::data::geometry::ogf_geometry::OgfGeometry;
use crate::data::ogf_model_type::OgfModelType;
use crate::ogf_skeleton::OgfSkeleton;
use crate::residue::OgfResidue;
use crate::residue::ogf_root_chunks::OgfRootChunks;

/// One visual with every chunk the engine's visual kinds read. The kind in `header.model_type` decides which chunks are
/// present.
///
/// - Every visual: header, texture and description (`dxRender_Visual`).
/// - Static: embedded geometry, or level buffers and their fast path (`Fvisual`); progressive adds sliding windows
///   (`FProgressive`).
/// - Hierarchy: children, nested or linked (`FHierrarhyVisual`).
/// - Tree: its placement and the level window table it draws from (`FTreeVisual`).
/// - Level of detail: an impostor (`FLOD`).
/// - Skeleton: bones, physics, user data and LOD (`CKinematics`), and motions, referenced or embedded
///   (`CKinematicsAnimated`).
///
/// The SDK's exporter adds a collision mesh no loader reads.
#[derive(Debug)]
pub struct OgfFile {
  pub header: OgfHeaderChunk,
  pub texture: Option<OgfTextureChunk>,
  /// Authors and tools of the visual, or the error reading them. The engine does not need it, so a malformed one does
  /// not fail the whole read.
  pub description: Option<XrfResult<OgfDescriptionChunk>>,
  /// Vertices and indices stored in the visual itself.
  pub geometry: Option<OgfGeometry>,
  /// Ranges of a level visual's geometry in `level.geom`.
  pub geometry_container: Option<OgfGeometryContainerChunk>,
  /// Ranges of a level visual's fast path in `level.geomX`.
  pub fastpath: Option<OgfFastpathChunk>,
  /// Sliding windows of a progressive visual.
  pub swi_data: Option<OgfSwiDataChunk>,
  /// Index of the level's window table a progressive tree draws from.
  pub swi_container: Option<OgfSwiContainerChunk>,
  /// Child visuals stored whole, such as a skeleton's meshes.
  pub children: Option<OgfChildrenChunk>,
  /// Child visuals by index into the level's visuals, used by a level hierarchy.
  pub children_links: Option<OgfChildrenLinkChunk>,
  /// Placement and lighting of a tree.
  pub tree_definition: Option<OgfTreeDefinitionChunk>,
  /// Impostor of a `MT_LOD` visual.
  pub lod_definition: Option<OgfLodDefinitionChunk>,
  pub bones: Option<OgfBonesChunk>,
  pub kinematics: Option<OgfKinematicsChunk>,
  pub ik_data: Option<OgfIkDataChunk>,
  pub user_data: Option<OgfUserDataChunk>,
  pub lods: Option<OgfLodsChunk>,
  /// Motions stored in the visual itself rather than referenced from an omf file.
  pub motions: Option<SkeletonMotionBank>,
  pub collision_vertices: Option<OgfCollisionVerticesChunk>,
  pub collision_indices: Option<OgfCollisionIndicesChunk>,
  /// Departure of the root chunks from a well-formed tree that the engine's loader does not notice.
  pub residue: Option<OgfResidue>,
}

impl OgfFile {
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_file(open_file(path, "OGF file was not read")?)
  }

  pub fn read_from_file(file: File) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_file(file)?)
  }

  /// Reads a visual held in memory.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let OgfRootChunks { chunks, residue } = OgfRootChunks::read(reader)?;

    Ok(Self {
      residue,
      ..Self::read_from_chunks(&chunks)?
    })
  }

  pub fn read_from_chunks<D: ChunkDataSource>(chunks: &[ChunkReader<D>]) -> XrfResult<Self> {
    let OgfSkeleton {
      bones,
      ik_data,
      kinematics,
      user_data,
      motions,
    } = OgfSkeleton::read_from_chunks(chunks)?;
    let header: OgfHeaderChunk = ChunkReader::find_required_by_id(chunks, OgfHeaderChunk::CHUNK_ID)?.read_xr()?;

    Ok(Self {
      bones,
      ik_data,
      texture: ChunkReader::read_optional_xr_by_id(chunks, OgfTextureChunk::CHUNK_ID)?,
      description: ChunkReader::find_optional_by_id(chunks, OgfDescriptionChunk::CHUNK_ID).map(|mut it| it.read_xr()),
      geometry: OgfGeometry::read_from_chunks(chunks, OgfModelType::from_raw(header.model_type))?,
      geometry_container: ChunkReader::read_optional_xr_by_id(chunks, OgfGeometryContainerChunk::CHUNK_ID)?,
      fastpath: ChunkReader::read_optional_xr_by_id(chunks, OgfFastpathChunk::CHUNK_ID)?,
      swi_data: ChunkReader::read_optional_xr_by_id(chunks, OgfSwiDataChunk::CHUNK_ID)?,
      swi_container: ChunkReader::read_optional_xr_by_id(chunks, OgfSwiContainerChunk::CHUNK_ID)?,
      children: ChunkReader::read_optional_by_id(chunks, OgfChildrenChunk::CHUNK_ID, OgfChildrenChunk::read)?,
      children_links: ChunkReader::read_optional_xr_by_id(chunks, OgfChildrenLinkChunk::CHUNK_ID)?,
      tree_definition: ChunkReader::read_optional_xr_by_id(chunks, OgfTreeDefinitionChunk::CHUNK_ID)?,
      lod_definition: ChunkReader::read_optional_xr_by_id(chunks, OgfLodDefinitionChunk::CHUNK_ID)?,
      collision_vertices: ChunkReader::read_optional_xr_by_id(chunks, OgfCollisionVerticesChunk::CHUNK_ID)?,
      collision_indices: ChunkReader::read_optional_xr_by_id(chunks, OgfCollisionIndicesChunk::CHUNK_ID)?,
      header,
      kinematics,
      user_data,
      lods: ChunkReader::read_optional_xr_by_id(chunks, OgfLodsChunk::CHUNK_ID)?,
      motions,
      // A chunk list cannot show root residue; `read_from_chunk` fills it in.
      residue: None,
    })
  }

  /// Reads only the motion references of the visual in `bytes`.
  pub fn read_motion_refs_from_bytes(bytes: Vec<u8>) -> XrfResult<Vec<String>> {
    Self::read_motion_refs_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads only the motion references of the visual `reader` opens.
  pub fn read_motion_refs_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Vec<String>> {
    let chunks: Vec<ChunkReader<D>> = OgfRootChunks::read(reader)?.chunks;
    let mut chunk: ChunkReader<D> =
      ChunkReader::find_one_of_required_by_id(&chunks, &OgfKinematicsChunk::CHUNK_IDS_BY_PRECEDENCE)?;
    let chunk_id: u32 = chunk.id;

    Ok(OgfKinematicsChunk::read(&mut chunk, chunk_id)?.motion_refs)
  }

  /// Returns the description when the visual carries a readable one.
  pub fn get_description(&self) -> Option<&OgfDescriptionChunk> {
    self
      .description
      .as_ref()
      .and_then(|description| description.as_ref().ok())
  }
}

#[cfg(test)]
mod tests {
  use std::io::ErrorKind;
  use std::path::PathBuf;

  use xray_chunk::{ChunkReadWrite, ChunkWriter};
  use xray_skeleton::{
    SkeletonMotion, SkeletonMotionBank, SkeletonMotionDefinition, SkeletonMotionPayload, SkeletonPart, SkeletonPartBone,
  };
  use xrf_error::{XrfError, XrfResult};
  use xrf_math::{Aabb, Sphere, Vector3d};
  use xrf_testing::GeneratedResources;

  use crate::chunks::visual::ogf_header_chunk::OgfHeaderChunk;
  use crate::ogf_file::OgfFile;

  fn new_chunk_bytes<C: ChunkReadWrite>(id: u32, value: &C) -> XrfResult<Vec<u8>> {
    let mut writer: ChunkWriter = ChunkWriter::new();

    writer.write_xr(value)?;

    writer.flush_chunk_into_buffer(id)
  }

  fn new_header_bytes() -> XrfResult<Vec<u8>> {
    new_chunk_bytes(
      OgfHeaderChunk::CHUNK_ID,
      &OgfHeaderChunk {
        version: 4,
        model_type: 3,
        shader_id: 0,
        bounding_box: Aabb {
          min: Vector3d::new(0.0, 0.0, 0.0),
          max: Vector3d::new(1.0, 1.0, 1.0),
        },
        bounding_sphere: Sphere {
          center: Vector3d::new(0.0, 0.0, 0.0),
          radius: 1.0,
        },
      },
    )
  }

  /// Each payload is labelled by its ordinal rather than its name.
  fn new_bank_bytes(names: &[&str]) -> XrfResult<Vec<u8>> {
    let mut bytes: Vec<u8> = Vec::new();

    SkeletonMotionBank {
      version: 4,
      parts: vec![SkeletonPart {
        name: String::from("default"),
        bones: vec![SkeletonPartBone {
          name: String::from("bip01"),
          run: 0,
        }],
      }],
      motions: names
        .iter()
        .enumerate()
        .map(|(ordinal, name)| SkeletonMotion {
          definition: SkeletonMotionDefinition {
            name: String::from(*name),
            motion: ordinal as u16,
            ..SkeletonMotionDefinition::new_mock(Vec::new())
          },
          payload: SkeletonMotionPayload {
            label: format!("embedded_{ordinal}"),
            count: 2,
            keys: vec![0, 1, 2, 3],
          },
        })
        .collect(),
    }
    .write_to(&mut bytes)?;

    Ok(bytes)
  }

  #[test]
  fn reads_the_bank_a_visual_embeds() -> XrfResult {
    let mut bytes: Vec<u8> = new_header_bytes()?;

    bytes.extend(new_bank_bytes(&["embedded_idle", "embedded_draw"])?);

    let file: OgfFile = OgfFile::read_from_bytes(bytes)?;
    let bank: &SkeletonMotionBank = file.motions.as_ref().expect("Expect the embedded bank");

    assert_eq!(
      bank.list_motion_names().collect::<Vec<&str>>(),
      ["embedded_idle", "embedded_draw"]
    );
    assert_eq!(bank.count_diverging_labels(), 2);

    Ok(())
  }

  #[test]
  fn refuses_half_an_embedded_bank() -> XrfResult {
    let mut bytes: Vec<u8> = new_header_bytes()?;
    let bank: Vec<u8> = new_bank_bytes(&["embedded_idle"])?;
    // The payloads chunk alone: its 8-byte header and declared size.
    let payloads: usize = 8 + u32::from_le_bytes(bank[4..8].try_into().expect("a size")) as usize;

    bytes.extend(&bank[..payloads]);

    assert!(
      OgfFile::read_from_bytes(bytes).is_err(),
      "Expect a visual whose motions have no definitions to be rejected, as the engine cannot name them"
    );

    Ok(())
  }

  #[test]
  fn reads_a_visual_without_embedded_motions() -> XrfResult {
    assert!(OgfFile::read_from_bytes(new_header_bytes()?)?.motions.is_none());

    Ok(())
  }

  #[test]
  fn answers_a_missing_file_as_an_io_error_naming_it() -> XrfResult {
    let path: PathBuf = GeneratedResources::create_dir("ogf_file/missing")?.join("absent.ogf");
    let error: XrfError = OgfFile::read_from_path(&path).expect_err("the file is absent");

    assert!(
      error
        .to_string()
        .starts_with(&format!("IO error: OGF file was not read: {}, error: ", path.display())),
      "{error}"
    );
    assert!(
      matches!(
        error,
        XrfError::Io {
          kind: ErrorKind::NotFound,
          ..
        }
      ),
      "{error:?}"
    );

    Ok(())
  }
}
