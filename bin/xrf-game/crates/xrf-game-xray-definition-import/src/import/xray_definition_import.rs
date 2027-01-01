use std::path::{Path, PathBuf};

use xray_spawn::AlifeClass;
use xrf_collections::BTreeSet;
use xrf_definition::{DefinitionIssues, DefinitionLayer, DefinitionSource};
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::{DirEntry, StagedBatch, WrittenFiles};
use xrf_game_config::ConfigFile;
use xrf_game_definition::DefinitionLoader;
use xrf_game_graph::LevelGraph;
use xrf_game_state::{GameDefinitions, LevelContents};
use xrf_level_source::LevelSpawnRelease;
use xrf_ltx_project::LtxProject;
use xrf_sound_definition::SoundDefinitions;
use xrf_sound_xray_import::ExistingSoundFiles;

use crate::armor::armor_import::ArmorImport;
use crate::body::body_zone_import::BodyZoneImport;
use crate::creature::creature_import::CreatureImport;
use crate::creature::creature_sections::CreatureSections;
use crate::damage::damage_type_import::DamageTypeImport;
use crate::damage::explosion_import::ExplosionImport;
use crate::difficulty::difficulty_import::DifficultyImport;
use crate::entity::entity_import::EntityImport;
use crate::entity::entity_sections::EntitySections;
use crate::entity::imported_references::ImportedReferences;
use crate::fact::info_portion_import::InfoPortionImport;
use crate::import::config_reader::ConfigReader;
use crate::import::definition_import_file::DefinitionImportFile;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::import::object_sections::ObjectSections;
use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_spawn::XraySpawn;
use crate::item::item_import::ItemImport;
use crate::level::level_graph_file::LevelGraphFile;
use crate::level::level_import::LevelImport;
use crate::loot::loot_counts_import::LootCountsImport;
use crate::patrol::patrol_import::PatrolImport;
use crate::placement::placement_import::PlacementImport;
use crate::relation::relation_import::RelationImport;
use crate::slot::slot_import::SlotImport;
use crate::sound::sound_definition_import::SoundDefinitionImport;
use crate::sound::sound_import::SoundImport;
use crate::visual::creature_visual_import::CreatureVisualImport;
use crate::weapon::ammo_import::AmmoImport;
use crate::weapon::launched_projectiles::LaunchedProjectiles;
use crate::weapon::projectile_import::ProjectileImport;
use crate::weapon::weapon_attachment_import::WeaponAttachmentImport;
use crate::weapon::weapon_hud_import::WeaponHudImport;
use crate::weapon::weapon_import::WeaponImport;
use crate::weapon::weapon_mount_import::WeaponMountImport;
use crate::weapon::weapon_strike_import::WeaponStrikeImport;
use crate::weapon::weapon_throw_import::WeaponThrowImport;

/// Definition files and level graphs made from a tree's X-Ray configs, sounds and spawn, with notes on the parts
/// left out and the game's own issues.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct XrayDefinitionImport {
  pub files: Vec<DefinitionImportFile>,
  pub graphs: Vec<LevelGraphFile>,
  pub notes: Vec<DefinitionImportNote>,
  /// Whether the tree has sounds that give settings, whose rules then replace all others for sounds.
  pub has_sounds: bool,
  /// Issues the game finds when it loads `files`. A failure must be mended by hand before the game starts.
  pub issues: DefinitionIssues,
}

impl XrayDefinitionImport {
  /// Reads the definitions of the tree of `project`, whose resolved `system.ltx` is `system`, its sounds, and the
  /// levels, placements and patrols of the spawn file `spawn`; `None` gives none. A kind without definitions gives no
  /// file.
  ///
  /// # Errors
  ///
  /// Returns an error listing every value the game would refuse, when a list of what a new game takes away or of what
  /// the dead drop, or the material library, does not read, when the rules would give a sound other settings than its
  /// own or the definitions another relation than the configs, or when a file's text cannot be formatted.
  pub fn read_tree(project: &LtxProject, system: &ConfigFile, spawn: Option<Vec<u8>>) -> XrfResult<Self> {
    Self::read(
      system,
      &XrayConfigFiles::read(project, system.get_ltx())?,
      spawn
        .map(|bytes| XraySpawn::read(bytes, LevelSpawnRelease::read_new_game(project)?))
        .transpose()?
        .as_ref(),
    )
  }

  /// Reads the definitions of `config`, of the other `files` and of `spawn`, as
  /// [`Self::read_tree`] does.
  ///
  /// # Errors
  ///
  /// Returns an error listing every value the game would refuse, when the definitions would give another relation than
  /// the configs, or when a file's text cannot be formatted.
  pub(crate) fn read(config: &ConfigFile, files: &XrayConfigFiles, spawn: Option<&XraySpawn>) -> XrfResult<Self> {
    let reader: ConfigReader<'_> = ConfigReader::new(config.get_ltx());
    let mut notes: Vec<DefinitionImportNote> = Vec::new();
    let mut references: ImportedReferences =
      ImportedReferences::new(SoundDefinitionImport::new(&files.sounds, &files.lossless));
    let items: ObjectSections<'_> = ObjectSections::read(&reader, AlifeClass::is_inventory_item, &mut notes);
    let slots: SlotImport = SlotImport::read(&reader, &items, files.game, &mut notes);
    let mounts: WeaponMountImport = WeaponMountImport::read(&reader, &items, &mut notes);
    let mut texts: Vec<DefinitionText> = ItemImport::read_all(
      &reader,
      &items,
      &slots,
      &mounts,
      files.game,
      &mut references,
      &mut notes,
    );
    let armor: DefinitionText = ArmorImport::read_all(&reader, &items, &mut references, &mut notes);
    let projectiles: LaunchedProjectiles = LaunchedProjectiles::read(&reader, &items, &mut notes);
    let ammo: DefinitionText = AmmoImport::read_all(&items, &projectiles, &mut references);
    let (mut hud_uses, firearms, launchers) =
      WeaponImport::read_all(&reader, &items, &mounts, &projectiles, &mut references, &mut notes);
    let throwables: DefinitionText =
      WeaponThrowImport::read_all(&reader, &items, &mut hud_uses, &mut references, &mut notes);
    let melee: DefinitionText =
      WeaponStrikeImport::read_all(&reader, &items, &mut hud_uses, &mut references, &mut notes);
    let huds: DefinitionText = WeaponHudImport::read_all(&reader, &hud_uses, &files.hud_motions, &mut notes);

    let attachments: DefinitionText =
      WeaponAttachmentImport::read_all(&items, &mounts, &launchers, &mut references, &mut notes);

    texts.extend([
      slots.write(),
      mounts.write(),
      armor,
      ammo,
      firearms,
      throwables,
      melee,
      attachments,
      huds,
    ]);

    let relations: RelationImport = RelationImport::read(&reader, &mut notes);

    texts.extend(relations.write());

    let visuals: CreatureVisualImport<'_> = CreatureVisualImport::read(&reader, &files.visuals, &mut notes);

    texts.extend(CreatureImport::read_all(
      &reader,
      &visuals,
      &slots,
      &relations,
      &mut references,
      &mut notes,
    ));
    texts.push(visuals.write());

    let entities: EntitySections<'_> = EntitySections::read(&reader, &mut notes);

    texts.push(ExplosionImport::read_all(
      &reader,
      &entities,
      &mut references,
      &mut notes,
    ));
    texts.push(ProjectileImport::read_all(
      &reader,
      &entities,
      &mut references,
      &mut notes,
    ));
    texts.extend(EntityImport::read_all(&entities, &references, &relations, &mut notes));
    texts.push(InfoPortionImport::read_all(&files.partners, &mut notes));
    texts.push(DamageTypeImport::read_all());
    texts.push(BodyZoneImport::read_all());

    let mut loot_names: BTreeSet<&str> = BTreeSet::new();

    if let Some(drops) = &files.drops {
      let import: LootCountsImport<'_> = LootCountsImport {
        items: &items,
        notes: &mut notes,
      };
      let (loot_counts, names): (DefinitionText, BTreeSet<&str>) = import.read_all(drops);

      texts.push(loot_counts);
      loot_names = names;
    }

    texts.push(DifficultyImport::read_all(
      &mut CreatureSections::new(&reader, &mut notes),
      &loot_names,
    ));
    notes.extend(reader.take_malformed());
    notes.extend(reader.list_unread());

    let mut graphs: Vec<LevelGraphFile> = Vec::new();

    if let Some(spawn) = spawn {
      let (levels, level_graphs) = LevelImport::read_all(spawn, &mut notes)?;

      texts.extend(levels);
      graphs = level_graphs;
      texts.extend(PlacementImport::read_all(
        spawn, &entities, &mounts, &relations, &mut notes,
      ));
      texts.extend(PatrolImport::read_all(spawn, &mut notes));
    }

    let issues: Vec<&str> = texts
      .iter()
      .flat_map(DefinitionText::get_issues)
      .map(String::as_str)
      .collect();

    if !issues.is_empty() {
      return Err(XrfError::invalid(format!(
        "the tree gives what the game does not take:\n{}",
        issues.join("\n")
      )));
    }

    let mut written: Vec<DefinitionImportFile> = texts
      .into_iter()
      .filter(|text| !text.is_empty())
      .map(DefinitionText::into_file)
      .collect::<XrfResult<_>>()?;

    written.extend(references.sounds.write()?);
    written.extend(SoundImport::read_all(&files.sounds, &mut notes)?);

    let (definitions, issues): (GameDefinitions, DefinitionIssues) = Self::load(&written, config);

    relations.check(&definitions.relations)?;

    if !graphs.is_empty() && issues.count_failures() == 0 {
      Self::check_graph(&definitions, &graphs)?;
    }

    Ok(Self {
      files: written,
      graphs,
      notes,
      has_sounds: files.sounds.iter().any(|it| it.sound.is_ok()),
      issues,
    })
  }

  /// Joins `graphs` into the world's graph as a start does, by the levels of `definitions`.
  ///
  /// # Errors
  ///
  /// Returns the error that a start would stop at, as for a vertex or an edge that is no number.
  fn check_graph(definitions: &GameDefinitions, graphs: &[LevelGraphFile]) -> XrfResult {
    definitions
      .levels
      .create_graph(|name| {
        let path: String = LevelGraphFile::get_path(name);
        let file: &LevelGraphFile = graphs
          .iter()
          .find(|graph| graph.path == path)
          .ok_or_else(|| XrfError::invalid(format!("the level '{name}' has no graph")))?;

        LevelGraph::decode(&file.bytes)
      })
      .map(drop)
      .map_err(|error| XrfError::invalid(format!("the game would refuse the spawn's graph: {error}")))
  }

  /// Loads `files` as the game does, those for sounds and those of each level apart, for the sections of `system`, and
  /// returns the definitions with every issue found.
  ///
  /// The writer checks each value by its field alone. This also finds what only the system reading a kind refuses.
  fn load(files: &[DefinitionImportFile], system: &ConfigFile) -> (GameDefinitions, DefinitionIssues) {
    let create_layer = |is_read: &dyn Fn(&str) -> bool| DefinitionLayer {
      files: files
        .iter()
        .filter(|file| is_read(&file.path))
        .map(DefinitionImportFile::to_source)
        .collect(),
    };
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let sounds: SoundDefinitions = SoundDefinitions::read(&[create_layer(&SoundImport::has_file)], &mut issues);
    let create_loader = |level: Option<&str>| {
      let layer: DefinitionLayer =
        create_layer(&|path| !SoundImport::has_file(path) && LevelImport::find_level(path) == level);

      DefinitionLoader::new(GameDefinitions::list_kinds(), &[layer])
    };
    let mut loader: DefinitionLoader = create_loader(None).with_others(sounds.get_names().clone());
    let definitions: GameDefinitions = GameDefinitions::read(&mut loader, Some(system));

    issues.append(loader.finish());

    for level in definitions.levels.list_names() {
      let mut loader: DefinitionLoader = create_loader(Some(level)).with_others(definitions.get_names().clone());

      LevelContents::read(&mut loader, level, &definitions);
      issues.append(loader.finish());
    }

    (definitions, issues)
  }

  /// Lists the files of levels, placements and sounds under `directory`, a tree's `definitions`, that this import does
  /// not write, such as those of another spawn's levels or written by hand. The game reads those of the levels it has,
  /// and all of those for sounds.
  ///
  /// # Errors
  ///
  /// Returns an IO error when a directory of them does not read.
  pub fn list_other_files(&self, directory: &Path) -> XrfResult<Vec<String>> {
    let mut others: Vec<String> = Self::list_files(
      directory,
      &[
        LevelImport::DIRECTORY,
        PlacementImport::DIRECTORY,
        SoundImport::DIRECTORY,
      ],
    )?;

    others.retain(|path| {
      let mut written = self
        .files
        .iter()
        .map(|file| &file.path)
        .chain(self.graphs.iter().map(|graph| &graph.path));

      !written.any(|it| it.eq_ignore_ascii_case(path))
    });

    Ok(others)
  }

  /// Reads the files for sounds under `directory`.
  ///
  /// # Errors
  ///
  /// Returns an IO error when a directory or a file does not read.
  fn read_existing_sounds(directory: &Path) -> XrfResult<ExistingSoundFiles> {
    Self::list_files(directory, &[SoundImport::DIRECTORY])?
      .into_iter()
      .map(|path| {
        Ok(DefinitionSource {
          bytes: xrf_fs::read_file(&directory.join(&path), "Definitions of sounds were not read")?,
          path,
        })
      })
      .collect::<XrfResult<_>>()
      .map(ExistingSoundFiles::new)
  }

  /// Lists the definition files and level graphs in `directories` below `directory`, and in those within them, by their
  /// paths there with `/` separators. A missing directory has none.
  ///
  /// # Errors
  ///
  /// Returns an IO error when a directory does not read.
  fn list_files(directory: &Path, directories: &[&str]) -> XrfResult<Vec<String>> {
    let mut found: Vec<String> = Vec::new();
    let mut directories: Vec<String> = directories.iter().copied().map(String::from).collect();

    while let Some(kind) = directories.pop() {
      let files: PathBuf = directory.join(&kind);

      if !files.is_dir() {
        continue;
      }

      for entry in xrf_fs::read_dir(files)? {
        let entry: DirEntry = entry?;
        let name: PathBuf = PathBuf::from(entry.file_name());
        let path: String = format!("{kind}/{}", name.display());

        if entry.file_type()?.is_dir() {
          directories.push(path);
        } else if XrayExtension::Ltx.matches_path(&name)
          || name
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case(LevelGraph::FILE_EXTENSION))
        {
          found.push(path);
        }
      }
    }

    found.sort();

    Ok(found)
  }

  /// Checks that nothing under `directory`, a tree's `definitions`, stands in the way of [`Self::write`].
  ///
  /// # Errors
  ///
  /// Returns an already-exists error when a file to replace exists and `is_forced` is not set, or an invalid error when
  /// a file for sounds that stays does not read beside the new ones.
  pub fn check_directory(&self, directory: &Path, is_forced: bool) -> XrfResult {
    self.find_old_sounds(directory, is_forced).map(|_| ())
  }

  /// Finds the files with settings of sounds under `directory` that the import replaces, once nothing there stands in
  /// its way. The game would read those files beside the new ones, so with sounds in the tree each counts as one to
  /// replace.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::check_directory`] does.
  fn find_old_sounds(&self, directory: &Path, is_forced: bool) -> XrfResult<WrittenFiles> {
    let existing: ExistingSoundFiles = if self.has_sounds {
      Self::read_existing_sounds(directory)?
    } else {
      ExistingSoundFiles::default()
    };
    let old_sounds: WrittenFiles = WrittenFiles::new(directory).with_files(existing.list_replaced());

    old_sounds
      .clone()
      .with_files(self.files.iter().map(|file| file.path.as_str()))
      .with_files(self.graphs.iter().map(|graph| graph.path.as_str()))
      .ensure_free(is_forced)?;

    let sounds: Vec<DefinitionSource> = self
      .files
      .iter()
      .filter(|file| SoundImport::has_file(&file.path))
      .map(DefinitionImportFile::to_source)
      .collect();

    existing.check_beside(&sounds)?;

    Ok(old_sounds)
  }

  /// Writes every file under `directory`, a tree's `definitions`, and returns the paths there of the old files with
  /// settings of sounds that it removed.
  ///
  /// # Errors
  ///
  /// Returns an error of [`Self::check_directory`] or of a file that cannot be written, with nothing changed, or an IO
  /// error when a written file cannot be put in place or an old one removed.
  pub fn write(&self, directory: &Path, is_forced: bool) -> XrfResult<Vec<String>> {
    let old_sounds: WrittenFiles = self.find_old_sounds(directory, is_forced)?;

    let staged: StagedBatch = StagedBatch::default();

    for file in &self.files {
      staged.stage_creating_directories(&directory.join(&file.path), file.text.as_bytes())?;
    }

    for graph in &self.graphs {
      staged.stage_creating_directories(&directory.join(&graph.path), &graph.bytes)?;
    }

    staged.publish()?;

    let written: Vec<PathBuf> = self.files.iter().map(|file| directory.join(&file.path)).collect();

    Ok(
      old_sounds
        .remove_stale(&written)?
        .iter()
        .map(|path| xrf_fs::format_portable_path(path.strip_prefix(directory).unwrap_or(path)))
        .collect(),
    )
  }
}
