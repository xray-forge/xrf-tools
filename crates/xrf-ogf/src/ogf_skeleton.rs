use xrf_chunk::{ChunkDataSource, ChunkReader};
use xrf_error::{XrfError, XrfResult};
use xrf_skeleton::{SkeletonMotion, SkeletonMotionDefinition, SkeletonMotionParametersChunk, SkeletonMotionsChunk};

use crate::chunks::skeleton::ogf_bones_chunk::OgfBonesChunk;
use crate::chunks::skeleton::ogf_ik_data_chunk::OgfIkDataChunk;
use crate::chunks::skeleton::ogf_kinematics_chunk::OgfKinematicsChunk;
use crate::chunks::skeleton::ogf_user_data_chunk::OgfUserDataChunk;
use crate::residue::OgfResidue;

/// A visual's skeleton chunks alone, what `CKinematics` and `CKinematicsAnimated` load: its bones, their physics
/// records, its user data, the animation files it names and the motions it embeds. Reading it skips the meshes, so it is what a
/// caller wanting only to pose or hit a visual reads.
#[derive(Debug, Default)]
pub struct OgfSkeleton {
  pub bones: Option<OgfBonesChunk>,
  pub ik_data: Option<OgfIkDataChunk>,
  pub kinematics: Option<OgfKinematicsChunk>,
  /// Ini text the visual carries for its owner (`LL_UserData`).
  pub user_data: Option<OgfUserDataChunk>,
  /// Motions stored inside the visual itself rather than referenced from an omf file.
  pub motions: Option<SkeletonMotionsChunk>,
  pub motion_parameters: Option<SkeletonMotionParametersChunk>,
}

impl OgfSkeleton {
  /// Reads the skeleton chunks of the visual `bytes` hold, skipping the rest.
  ///
  /// # Errors
  ///
  /// Returns an error when the root chunks or a skeleton chunk do not read, or embedded motions come unpaired.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    let (chunks, _) = OgfResidue::read_root_chunks(&mut ChunkReader::from_vec(bytes)?)?;

    Self::read_from_chunks(&chunks)
  }

  /// Reads the skeleton chunks among a visual's root `chunks`.
  ///
  /// # Errors
  ///
  /// Returns an error when a skeleton chunk does not read, or embedded motions come unpaired.
  pub fn read_from_chunks<D: ChunkDataSource>(chunks: &[ChunkReader<D>]) -> XrfResult<Self> {
    // Bones are read up front because the ik data chunk stores no count of its own and has one record per bone, so it
    // can only be read once the bone list is known.
    let bones: Option<OgfBonesChunk> = match ChunkReader::find_optional_by_id(chunks, OgfBonesChunk::CHUNK_ID) {
      Some(mut it) => Some(it.read_xr()?),
      None => None,
    };
    let ik_data: Option<OgfIkDataChunk> = match (
      &bones,
      ChunkReader::find_optional_by_id(chunks, OgfIkDataChunk::CHUNK_ID),
    ) {
      (Some(bones), Some(mut it)) => Some(OgfIkDataChunk::read(&mut it, bones.bones.len())?),
      _ => None,
    };
    let motions: Option<SkeletonMotionsChunk> =
      match ChunkReader::find_optional_by_id(chunks, SkeletonMotionsChunk::CHUNK_ID) {
        Some(mut it) => Some(it.read_xr()?),
        None => None,
      };
    let motion_parameters: Option<SkeletonMotionParametersChunk> =
      match ChunkReader::find_optional_by_id(chunks, SkeletonMotionParametersChunk::CHUNK_ID) {
        Some(mut it) => Some(it.read_xr()?),
        None => None,
      };

    Self::assert_motions_are_paired(motions.as_ref(), motion_parameters.as_ref())?;

    let user_data: Option<OgfUserDataChunk> = match ChunkReader::find_optional_by_id(chunks, OgfUserDataChunk::CHUNK_ID)
    {
      Some(mut it) => Some(it.read_xr()?),
      None => None,
    };

    Ok(Self {
      bones,
      ik_data,
      kinematics: match ChunkReader::find_one_of_optional_by_id(
        chunks,
        &[OgfKinematicsChunk::CHUNK_ID, OgfKinematicsChunk::CHUNK_ID_OLD],
      ) {
        Some(mut it) => {
          let id: u32 = it.id;

          Some(OgfKinematicsChunk::read(&mut it, id)?)
        }
        None => None,
      },
      user_data,
      motions,
      motion_parameters,
    })
  }

  /// Every motion the visual embeds: each definition with the payload at its ordinal.
  pub fn get_motions(&self) -> impl Iterator<Item = (&SkeletonMotionDefinition, &SkeletonMotion)> {
    self
      .motion_parameters
      .as_ref()
      .zip(self.motions.as_ref())
      .into_iter()
      .flat_map(|(parameters, motions)| parameters.motions.iter().zip(motions.motions.iter()))
  }

  /// Rejects embedded motion chunks that cannot be paired by ordinal.
  fn assert_motions_are_paired(
    motions: Option<&SkeletonMotionsChunk>,
    motion_parameters: Option<&SkeletonMotionParametersChunk>,
  ) -> XrfResult {
    match (motions, motion_parameters) {
      (Some(motions), Some(parameters)) if motions.motions.len() != parameters.motions.len() => {
        Err(XrfError::new_invalid_error(format!(
          "Unexpected data stored in OGF file, count of embedded motions and motions definitions mismatch: {} got, {} expected",
          parameters.motions.len(),
          motions.motions.len()
        )))
      }
      (Some(_), None) => Err(XrfError::new_invalid_error(
        "Unexpected data stored in OGF file, embedded motions are stored without motion definitions",
      )),
      (None, Some(_)) => Err(XrfError::new_invalid_error(
        "Unexpected data stored in OGF file, motion definitions are stored without embedded motions",
      )),
      _ => Ok(()),
    }
  }
}
