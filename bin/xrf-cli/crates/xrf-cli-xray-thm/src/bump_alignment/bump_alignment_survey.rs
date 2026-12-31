use xrf_dds::DdsFile;
use xrf_error::XrfResult;
use xrf_job::parallel::prelude::*;
use xrf_material::{XrayBumpNaming, XrayMaterialBump, XrayMaterialDeclaration, XrayMaterialDescriptor};
use xrf_material_xray_import::XrayMaterialResolver;
use xrf_texture::{BumpAlignment, BumpAlignmentLevel};
use xrf_vfs::{XrayAsset, XrayAssetType, XrayResolution, XraySearch};

use crate::bump_alignment::bump_alignment_outcome::BumpAlignmentOutcome;
use crate::bump_alignment::bump_alignment_set::BumpAlignmentSet;

/// Survey of every texture set whose descriptor declares a bump, each compared with its diffuse.
pub(crate) struct BumpAlignmentSurvey {
  /// Number of descriptors read.
  pub descriptors: usize,
  /// One set per descriptor that declares a bump the engine reads, in path order.
  pub sets: Vec<BumpAlignmentSet>,
}

impl BumpAlignmentSurvey {
  /// Surveys the descriptors of `listed`, resolving the files they name through `search`.
  ///
  /// Files resolve as the renderer finds them outside any level. A survey of a subtree still finds a bump kept outside
  /// it.
  pub(crate) fn run(search: &XraySearch, listed: &XraySearch) -> Self {
    let descriptors: Vec<XrayAsset> = listed.list_assets(XrayAssetType::Thm);
    // Decoding is the survey's whole cost, and each set decodes independently. The result keeps the listing's order.
    let sets: Vec<BumpAlignmentSet> = descriptors
      .par_iter()
      .filter_map(|descriptor| Self::survey(search, descriptor))
      .collect();

    Self {
      descriptors: descriptors.len(),
      sets,
    }
  }

  /// Compares the set of one descriptor, or returns `None` when it declares no bump the engine reads.
  fn survey(search: &XraySearch, descriptor: &XrayAsset) -> Option<BumpAlignmentSet> {
    let material: XrayMaterialDescriptor = XrayMaterialResolver::describe_descriptor(search, descriptor);
    let (XrayMaterialDeclaration::Declared { name, .. }, Some(bump)) = (&material.declaration, &material.bump) else {
      return None;
    };
    let reference: Option<String> = descriptor.to_reference();
    let diffuse: Option<XrayAsset> = reference
      .as_ref()
      .and_then(|reference| search.resolve(XrayAssetType::Dds, reference).ok())
      .and_then(XrayResolution::into_asset);
    let bump_file: Option<&XrayAsset> = Self::declared_file(bump);
    let is_borrowed: bool =
      reference.is_none_or(|reference| !name.eq_ignore_ascii_case(&XrayBumpNaming::bump_of(&reference)));

    Some(BumpAlignmentSet {
      descriptor: descriptor.get_logical_path().as_str().to_owned(),
      diffuse: diffuse
        .as_ref()
        .map(|asset| asset.get_logical_path().as_str().to_owned()),
      bump: name.clone(),
      bump_file: bump_file.map(|asset| asset.get_logical_path().as_str().to_owned()),
      is_borrowed,
      outcome: match (&diffuse, bump_file) {
        (None, _) => BumpAlignmentOutcome::MissingDiffuse,
        (_, None) => BumpAlignmentOutcome::MissingBump,
        (Some(diffuse), Some(bump)) => match Self::read(search, diffuse, bump) {
          Ok(alignment) => BumpAlignmentOutcome::Measured { alignment },
          Err(error) => BumpAlignmentOutcome::Unread {
            reason: error.to_string(),
          },
        },
      },
    })
  }

  /// Returns the file the declaration names, never the replacement the renderer binds for a missing one.
  fn declared_file(bump: &XrayMaterialBump) -> Option<&XrayAsset> {
    bump
      .bump
      .is_declared_file()
      .then(|| bump.bump.resolution.get_asset())
      .flatten()
  }

  /// Reads and compares one set.
  ///
  /// Each file is dropped once its level is decoded, because holding whole files through the comparison on every worker
  /// would take most of the survey's memory.
  fn read(search: &XraySearch, diffuse: &XrayAsset, bump: &XrayAsset) -> XrfResult<BumpAlignment> {
    let diffuse: BumpAlignmentLevel = Self::read_level(search, diffuse)?;
    let bump: BumpAlignmentLevel = Self::read_level(search, bump)?;

    Ok(BumpAlignment::compare(&diffuse, &bump))
  }

  fn read_level(search: &XraySearch, texture: &XrayAsset) -> XrfResult<BumpAlignmentLevel> {
    BumpAlignmentLevel::read(&DdsFile::read_from_vec(search.read_asset(texture)?)?)
  }
}
