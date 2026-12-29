use std::path::Path;

use xray_spawn::AlifeClass;
use xrf_dialog::DialogPartners;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, WrittenFiles};
use xrf_game_config::ConfigFile;
use xrf_game_definition::{DefinitionIssues, DefinitionLayer, DefinitionLoader, DefinitionSource};
use xrf_game_state::GameDefinitions;
use xrf_vfs::XraySearch;

use crate::armor::armor_import::ArmorImport;
use crate::creature::creature_import::CreatureImport;
use crate::entity::entity_import::EntityImport;
use crate::entity::imported_references::ImportedReferences;
use crate::fact::info_portion_import::InfoPortionImport;
use crate::import::config_reader::ConfigReader;
use crate::import::definition_import_file::DefinitionImportFile;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::import::object_sections::ObjectSections;
use crate::item::item_import::ItemImport;
use crate::weapon::ammo_import::AmmoImport;
use crate::weapon::weapon_hud_import::WeaponHudImport;
use crate::weapon::weapon_import::WeaponImport;

/// Definition files made from a tree's X-Ray configs, with notes on the parts left out and the game's own issues.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct XrayDefinitionImport {
  pub files: Vec<DefinitionImportFile>,
  pub notes: Vec<DefinitionImportNote>,
  /// Issues the game finds when it loads `files`. A failure must be mended by hand before the game starts.
  pub issues: DefinitionIssues,
}

impl XrayDefinitionImport {
  /// Reads the definitions of the tree of `search`, whose resolved `system.ltx` is `system`. A kind without definitions
  /// gives no file.
  ///
  /// # Errors
  ///
  /// Returns an error listing every value the game would refuse, or when a file's text cannot be formatted.
  pub fn read_tree(search: &XraySearch, system: &ConfigFile) -> XrfResult<Self> {
    Self::read(system, &InfoPortionImport::read_listed(search, system.get_ltx()))
  }

  /// Reads the definitions of `config` and of the info portions of `partners`, as [`Self::read_tree`] does.
  ///
  /// # Errors
  ///
  /// Returns an error listing every value the game would refuse, or when a file's text cannot be formatted.
  pub(crate) fn read(config: &ConfigFile, partners: &DialogPartners) -> XrfResult<Self> {
    let reader: ConfigReader<'_> = ConfigReader::new(config.get_ltx());
    let mut notes: Vec<DefinitionImportNote> = Vec::new();
    let mut references: ImportedReferences = ImportedReferences::default();
    let items: ObjectSections<'_> = ObjectSections::read(&reader, AlifeClass::is_inventory_item, &mut notes);
    let mut texts: Vec<DefinitionText> = ItemImport::read_all(&items, &mut references, &mut notes);
    let armor: DefinitionText = ArmorImport::read_all(&reader, &items, &mut references, &mut notes);
    let ammo: DefinitionText = AmmoImport::read_all(&items, &mut references);
    let (hud_names, firearms) = WeaponImport::read_all(&reader, &items, &mut references, &mut notes);
    let huds: DefinitionText = WeaponHudImport::read_all(&reader, &hud_names, &mut notes);

    texts.extend([armor, ammo, firearms, huds]);
    texts.extend(CreatureImport::read_all(&reader, &mut references, &mut notes));
    texts.extend(EntityImport::read_all(&reader, &references, &mut notes));
    notes.extend(reader.take_malformed());
    notes.extend(reader.list_unread());
    texts.push(InfoPortionImport::read_all(partners, &mut notes));

    let issues: Vec<&str> = texts
      .iter()
      .flat_map(DefinitionText::get_issues)
      .map(String::as_str)
      .collect();

    if !issues.is_empty() {
      return Err(XrfError::invalid(format!(
        "the configs give what the game does not take:\n{}",
        issues.join("\n")
      )));
    }

    let files: Vec<DefinitionImportFile> = texts
      .into_iter()
      .filter(|text| !text.is_empty())
      .map(DefinitionText::into_file)
      .collect::<XrfResult<_>>()?;

    Ok(Self {
      issues: Self::load(&files, config),
      files,
      notes,
    })
  }

  /// Loads `files` as the game does, for the sections of `system`, and returns every issue it finds.
  ///
  /// The writer checks each value by its field alone. This also finds what only the system reading a kind refuses.
  fn load(files: &[DefinitionImportFile], system: &ConfigFile) -> DefinitionIssues {
    let mut loader: DefinitionLoader = DefinitionLoader::new(
      GameDefinitions::list_kinds(),
      &[DefinitionLayer {
        files: files
          .iter()
          .map(|file| DefinitionSource {
            path: file.path.clone(),
            bytes: file.text.clone().into_bytes(),
          })
          .collect(),
      }],
    );

    GameDefinitions::read(&mut loader, Some(system));
    loader.finish()
  }

  /// Writes every file under `directory`, a tree's `definitions`.
  ///
  /// # Errors
  ///
  /// Returns an already-exists error, with nothing written, when a file exists and `is_forced` is not set, or an IO
  /// error when a file cannot be written.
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
