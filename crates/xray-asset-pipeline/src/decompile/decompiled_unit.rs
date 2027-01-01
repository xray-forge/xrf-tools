use xrf_error::{XrfError, XrfResult};
use xrf_fs::UnpackedDirectory;
use xrf_vfs::XrayLogicalPath;

use crate::decompile::decompiled_file::DecompiledFile;
use crate::form::{SourceForm, SourceMatch};
use crate::rule::{AssetError, AssetFinding, AssetRule, AssetUnit};

/// Rawdata made from a unit of the gamedata.
pub(crate) struct DecompiledUnit {
  pub(crate) unit: AssetUnit,
  pub(crate) files: Vec<DecompiledFile>,
  /// Reason the file is kept as it is although its rule has a source form.
  pub(crate) unconverted: Option<AssetFinding>,
}

impl DecompiledUnit {
  /// Decompiles `bytes` by the rule of `unit`, then packs the sources back to check them. A file that does not come
  /// back, or of a kind the form does not support, is kept as it is.
  ///
  /// # Errors
  ///
  /// Returns an error naming the file when its rule does not read it, or does not read the sources it made.
  pub(crate) fn of(unit: AssetUnit, bytes: Vec<u8>) -> Result<Self, AssetError> {
    let Some(form) = unit.rule.get_source_form() else {
      return Ok(Self::keep(&unit.asset, bytes, None));
    };

    match Self::unpack(&unit, form, &bytes) {
      Err(XrfError::Unsupported { message }) => Ok(Self::keep(&unit.asset, bytes, Some(message))),
      decompiled => decompiled.map_err(|error| AssetError::new(&unit.asset, error.to_string())),
    }
  }

  /// Unpacks the unit into the files of `form`, or keeps it when they do not pack back into it.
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

  /// Keeps the file at `asset` as it is, with the reason when its rule has a source form.
  pub(crate) fn keep(asset: &XrayLogicalPath, bytes: Vec<u8>, unconverted: Option<String>) -> Self {
    Self {
      unit: AssetUnit::new(asset, AssetRule::Kept),
      files: vec![DecompiledFile {
        path: asset.clone(),
        bytes,
      }],
      unconverted: unconverted.map(|reason| AssetFinding::new(asset, reason)),
    }
  }
}
