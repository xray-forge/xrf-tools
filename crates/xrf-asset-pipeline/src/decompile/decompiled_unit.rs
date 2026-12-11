use xrf_error::{XrfError, XrfResult};
use xrf_fs::UnpackedDirectory;
use xrf_vfs::XrayLogicalPath;

use crate::decompile::decompiled_file::DecompiledFile;
use crate::form::{SourceForm, SourceMatch};
use crate::rule::{AssetRefusal, AssetRule, AssetUnit};

/// The rawdata a unit of the gamedata gives.
pub(crate) struct DecompiledUnit {
  pub(crate) unit: AssetUnit,
  pub(crate) files: Vec<DecompiledFile>,
  /// Why the file is kept as it is, where its rule has a form for it.
  pub(crate) unconverted: Option<AssetRefusal>,
}

impl DecompiledUnit {
  /// Decompiles the file holding `bytes` by the rule of its `unit`, and proves the form on the spot: a file its sources
  /// would not compile back into, as the form judges it, is kept as it is, and so is one of a kind the form does not
  /// support.
  ///
  /// # Errors
  ///
  /// Returns the refusal naming the file where its rule does not read it, or not what it made of it.
  pub(crate) fn of(unit: AssetUnit, bytes: Vec<u8>) -> Result<Self, AssetRefusal> {
    let Some(form) = unit.rule.get_source_form() else {
      return Ok(Self::keep(&unit.asset, bytes, None));
    };

    match Self::unpack(&unit, form, &bytes) {
      Err(XrfError::Unsupported { message }) => Ok(Self::keep(&unit.asset, bytes, Some(message))),
      decompiled => decompiled.map_err(|error| AssetRefusal::new(&unit.asset, error.to_string())),
    }
  }

  /// The unit as the files `form` makes of it, or kept where they would not be packed back into it.
  fn unpack(unit: &AssetUnit, form: &dyn SourceForm, bytes: &[u8]) -> XrfResult<Self> {
    let asset: &XrayLogicalPath = &unit.asset;
    let path: XrayLogicalPath = form.get_directory(asset)?;
    let mut directory: UnpackedDirectory = UnpackedDirectory::new(path.to_host_relative_path());

    form.unpack(asset, bytes.to_vec(), &mut directory)?;

    if let SourceMatch::Different(difference) = form.compare(asset, &form.pack(asset, &directory)?, bytes)? {
      return Ok(Self::keep(asset, bytes.to_vec(), Some(difference)));
    }

    Ok(Self {
      unit: unit.clone(),
      files: directory
        .into_files()
        .into_iter()
        .map(|(name, bytes)| {
          Ok(DecompiledFile {
            path: path.join(&name)?,
            bytes,
          })
        })
        .collect::<XrfResult<_>>()?,
      unconverted: None,
    })
  }

  /// The file at `asset` as it is, and why where its rule has a form for it.
  pub(crate) fn keep(asset: &XrayLogicalPath, bytes: Vec<u8>, unconverted: Option<String>) -> Self {
    Self {
      unit: AssetUnit::new(asset, AssetRule::Kept),
      files: vec![DecompiledFile {
        path: asset.clone(),
        bytes,
      }],
      unconverted: unconverted.map(|reason| AssetRefusal::new(asset, reason)),
    }
  }
}
