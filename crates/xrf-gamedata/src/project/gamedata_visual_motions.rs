use std::sync::Arc;

use xray_chunk::ChunkReader;
use xray_ogf::OgfFile;
use xray_omf::OmfFile;
use xrf_collections::BTreeSet;
use xrf_error::{XrfError, XrfResult};
use xrf_job::JobHandle;
use xrf_vfs::XrayAssetType;

use crate::project::gamedata_project::GamedataProject;

/// Reads the motions of a skinned visual from the motion banks its motion refs name.
pub(crate) struct GamedataVisualMotions;

impl GamedataVisualMotions {
  /// Reads the motion refs of a visual, or `None` for a static one.
  ///
  /// # Errors
  ///
  /// Returns an error when the visual does not read up to its motion refs.
  pub(crate) fn read_refs(project: &GamedataProject, visual_path: &str) -> XrfResult<Option<Vec<String>>> {
    match project
      .read_bytes(visual_path)
      .and_then(ChunkReader::from_vec)
      .and_then(|mut chunk| OgfFile::read_motion_refs_from_chunk(&mut chunk))
    {
      Ok(refs) => Ok(Some(refs)),
      Err(XrfError::NotFound { .. }) => Ok(None),
      Err(error) => Err(error),
    }
  }

  /// Returns the logical paths of the motion banks one ref names, which may be a `*` mask.
  ///
  /// # Errors
  ///
  /// Returns an error when the ref is not a valid reference.
  pub(crate) fn resolve_banks(project: &GamedataProject, motion_ref: &str) -> XrfResult<BTreeSet<String>> {
    Ok(
      project
        .resolve_all(XrayAssetType::Omf, motion_ref)?
        .into_iter()
        .filter(|location| location.is_type(XrayAssetType::Omf))
        .map(|location| location.get_logical_path().to_string())
        .collect(),
    )
  }

  /// Returns the names of every motion in a bank. The parsed bank is retained, since other checks read it too.
  ///
  /// # Errors
  ///
  /// Returns an error when the bank does not read.
  pub(crate) fn read_names(project: &GamedataProject, bank_path: &str) -> XrfResult<Vec<String>> {
    let bank: Arc<OmfFile> = project.read_parsed(bank_path, OmfFile::read_from_chunk)?;

    Ok(bank.bank.list_motion_names().map(str::to_owned).collect())
  }

  /// Reads every motion a visual plays, or `None` for a static visual.
  ///
  /// # Errors
  ///
  /// Returns an error on cancellation, or when the visual, a ref or a bank does not read.
  pub(crate) fn read_all(
    project: &GamedataProject,
    visual_path: &str,
    job: &JobHandle,
  ) -> XrfResult<Option<BTreeSet<String>>> {
    let Some(refs) = Self::read_refs(project, visual_path)? else {
      return Ok(None);
    };

    let mut motions: BTreeSet<String> = BTreeSet::new();

    for motion_ref in &refs {
      for bank in Self::resolve_banks(project, motion_ref)? {
        job.check_cancelled()?;

        motions.extend(Self::read_names(project, &bank)?);
      }
    }

    Ok(Some(motions))
  }
}
