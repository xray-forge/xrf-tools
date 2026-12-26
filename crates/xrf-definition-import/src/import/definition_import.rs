use std::path::Path;

use serde::Serialize;
use xrf_error::XrfResult;
use xrf_fs::{StagedFile, WrittenFiles};
use xrf_ltx::Ltx;

use crate::armor::armor_import::ArmorImport;
use crate::creature::creature_import::CreatureImport;
use crate::import::definition_import_file::DefinitionImportFile;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::item::item_import::ItemImport;
use crate::weapon::ammo_import::AmmoImport;
use crate::weapon::weapon_hud_import::WeaponHudImport;
use crate::weapon::weapon_import::WeaponImport;

/// The definition files a tree's X-Ray configs give, with what they do not carry over.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
pub struct DefinitionImport {
  pub files: Vec<DefinitionImportFile>,
  pub notes: Vec<DefinitionImportNote>,
}

impl DefinitionImport {
  /// Reads the definitions of `system`, the resolved `system.ltx`. A kind of thing it has none of gives no file.
  ///
  /// # Errors
  ///
  /// Returns an error when a value would not read back from the file as it is.
  pub fn read(system: &Ltx) -> XrfResult<Self> {
    let mut notes: Vec<DefinitionImportNote> = Vec::new();
    let mut files: Vec<DefinitionImportFile> = ItemImport::read_all(system, &mut notes)?;
    let armor_file: Option<DefinitionImportFile> = ArmorImport::read_all(system, &mut notes)?;
    let (ammo, ammo_file) = AmmoImport::read_all(system)?;
    let (huds, firearm_file) = WeaponImport::read_all(system, &ammo, &mut notes)?;

    files.extend(armor_file);
    files.extend(ammo_file);
    files.extend(firearm_file);
    files.extend(WeaponHudImport::read_all(system, &huds, &mut notes)?);

    files.extend(CreatureImport::read_all(system, &mut notes)?);

    Ok(Self { files, notes })
  }

  /// Writes every file under `directory`, a tree's `definitions`.
  ///
  /// # Errors
  ///
  /// Returns an already-exists error, with nothing written, when a file is there and `is_forced` is not set; an IO
  /// error when one cannot be written.
  pub fn write(&self, directory: &Path, is_forced: bool) -> XrfResult {
    WrittenFiles::new(directory)
      .with_files(self.files.iter().map(|file| file.path.as_str()))
      .ensure_free(is_forced)?;

    for file in &self.files {
      StagedFile::write_creating_directories(&directory.join(&file.path), file.text.as_bytes())?;
    }

    Ok(())
  }
}
