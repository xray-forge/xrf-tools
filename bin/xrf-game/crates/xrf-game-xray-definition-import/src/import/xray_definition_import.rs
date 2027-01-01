use xray_spawn::AlifeClass;
use xrf_collections::BTreeSet;
use xrf_definition::DefinitionIssues;
use xrf_error::{XrfError, XrfResult};
use xrf_game_config::ConfigFile;
use xrf_level_source::LevelSpawnRelease;
use xrf_ltx_project::LtxProject;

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
use crate::import::loaded_definitions::LoadedDefinitions;
use crate::import::object_sections::ObjectSections;
use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_spawn::XraySpawn;
use crate::item::item_import::ItemImport;
use crate::level::imported_levels::ImportedLevels;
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
use crate::weapon::imported_weapons::ImportedWeapons;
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
    let mut weapons: ImportedWeapons =
      WeaponImport::read_all(&reader, &items, &mounts, &projectiles, &mut references, &mut notes);
    let throwables: DefinitionText =
      WeaponThrowImport::read_all(&reader, &items, &mut weapons.huds, &mut references, &mut notes);
    let melee: DefinitionText =
      WeaponStrikeImport::read_all(&reader, &items, &mut weapons.huds, &mut references, &mut notes);
    let huds: DefinitionText = WeaponHudImport::read_all(&reader, &weapons.huds, &files.hud_motions, &mut notes);

    let attachments: DefinitionText =
      WeaponAttachmentImport::read_all(&items, &mounts, &weapons.launchers, &mut references, &mut notes);

    texts.extend([
      slots.write(),
      mounts.write(),
      armor,
      ammo,
      weapons.text,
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

    let loot_counts: Option<DefinitionText> = files.drops.as_ref().map(|drops| {
      LootCountsImport {
        items: &items,
        notes: &mut notes,
      }
      .read_all(drops)
    });
    let loot_names: BTreeSet<&str> = loot_counts.iter().flat_map(DefinitionText::list_names).collect();

    let difficulties: DefinitionText =
      DifficultyImport::read_all(&mut CreatureSections::new(&reader, &mut notes), &loot_names);

    texts.extend(loot_counts);
    texts.push(difficulties);
    notes.extend(reader.take_malformed());
    notes.extend(reader.list_unread());

    let mut graphs: Vec<LevelGraphFile> = Vec::new();

    if let Some(spawn) = spawn {
      let levels: ImportedLevels = LevelImport::read_all(spawn, &mut notes)?;

      texts.extend(levels.texts);
      graphs = levels.graphs;
      texts.extend(
        PlacementImport {
          released: &spawn.released,
          entities: &entities,
          mounts: &mounts,
          relations: &relations,
          notes: &mut notes,
        }
        .read_all(spawn),
      );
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

    let loaded: LoadedDefinitions = LoadedDefinitions::load(&written, config);

    relations.check(&loaded.definitions.relations)?;

    if !graphs.is_empty() && loaded.issues.count_failures() == 0 {
      loaded.check_graph(&graphs)?;
    }

    Ok(Self {
      files: written,
      graphs,
      notes,
      has_sounds: files.sounds.iter().any(|it| it.sound.is_ok()),
      issues: loaded.issues,
    })
  }

  /// Lists the paths of the definition files and the level graphs.
  pub(crate) fn list_paths(&self) -> impl Iterator<Item = &str> {
    self
      .files
      .iter()
      .map(|file| file.path.as_str())
      .chain(self.graphs.iter().map(|graph| graph.path.as_str()))
  }
}
