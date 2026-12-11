use xrf_error::XrfResult;
use xrf_fs::UnpackedDirectory;

use crate::decompile::decompiled_file::DecompiledFile;
use crate::form::DirectoryForm;
use crate::rule::{AssetRefusal, AssetRule, AssetUnit};

/// The rawdata a unit of the gamedata gives.
pub(crate) struct DecompiledUnit {
  pub(crate) unit: AssetUnit,
  pub(crate) files: Vec<DecompiledFile>,
  /// Why the file is kept as it is, where its rule has a form for it.
  pub(crate) unconverted: Option<AssetRefusal>,
}

impl DecompiledUnit {
  /// Decompiles the file holding `bytes` by the rule of its `unit`, and proves the form on the spot: a file its
  /// directory would not compile back into, byte for byte, is kept as it is.
  ///
  /// # Errors
  ///
  /// Returns the refusal naming the file where its rule does not read it, or not what it made of it.
  pub(crate) fn of(unit: AssetUnit, bytes: Vec<u8>) -> Result<Self, AssetRefusal> {
    let Some(form) = unit.rule.get_directory_form() else {
      return Ok(Self::keep(unit, bytes, None));
    };

    let directory: Option<UnpackedDirectory> =
      Self::unpack(&unit, form, &bytes).map_err(|error| AssetRefusal::new(&unit.asset, error.to_string()))?;

    let Some(directory) = directory else {
      let reason: AssetRefusal =
        AssetRefusal::new(&unit.asset, "packing its unpacked files would not give its bytes back");

      return Ok(Self::keep(
        AssetUnit::new(&unit.asset, AssetRule::Kept),
        bytes,
        Some(reason),
      ));
    };

    let files: Vec<DecompiledFile> = directory
      .into_files()
      .into_iter()
      .map(|(name, bytes)| {
        Ok(DecompiledFile {
          path: unit.asset.join(&name)?,
          bytes,
        })
      })
      .collect::<XrfResult<_>>()
      .map_err(|error| AssetRefusal::new(&unit.asset, error.to_string()))?;

    Ok(Self {
      unit,
      files,
      unconverted: None,
    })
  }

  /// The directory `form` makes of `bytes`, or none where it would not give them back.
  fn unpack(unit: &AssetUnit, form: &dyn DirectoryForm, bytes: &[u8]) -> XrfResult<Option<UnpackedDirectory>> {
    let mut directory: UnpackedDirectory = UnpackedDirectory::new(unit.asset.to_host_relative_path());

    form.unpack(bytes.to_vec(), &mut directory)?;

    Ok((form.pack(&directory)? == bytes).then_some(directory))
  }

  fn keep(unit: AssetUnit, bytes: Vec<u8>, unconverted: Option<AssetRefusal>) -> Self {
    Self {
      files: vec![DecompiledFile {
        path: unit.asset.clone(),
        bytes,
      }],
      unit,
      unconverted,
    }
  }
}
