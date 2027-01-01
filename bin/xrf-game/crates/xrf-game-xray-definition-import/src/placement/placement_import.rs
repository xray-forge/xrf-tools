use xray_spawn::{
  AlifeClass, AlifeObject, AlifeObjectClimable, AlifeObjectInherited, AlifeObjectTraderAbstract, Shape,
  SpawnPlacedObject, SpawnPlacedObjects,
};
use xrf_collections::{BTreeMap, BTreeSet, HashMap};
use xrf_game_alife::AlifeSwitching;
use xrf_game_definition::{DefinitionChoice, DefinitionPart, DefinitionWriter, WrittenDefinition};
use xrf_game_objects::{ObjectTrader, ObjectVisual, PlacementKey};
use xrf_game_simulation::SimulationCreature;
use xrf_game_state::PlacementDefinition;
use xrf_level_source::LevelSpawnRelease;
use xrf_ltx::Section;
use xrf_math::glam::Vec3;

use crate::entity::entity_import::EntityImport;
use crate::entity::entity_section::EntitySection;
use crate::entity::entity_sections::EntitySections;
use crate::import::config_vector::ConfigVector;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::import::xray_spawn::XraySpawn;
use crate::level::level_import::LevelImport;
use crate::placement::custom_data_import::CustomDataImport;
use crate::placement::light_import::LightImport;
use crate::placement::placed_item_import::PlacedItemImport;
use crate::placement::volume_import::VolumeImport;
use crate::relation::relation_import::RelationImport;
use crate::weapon::weapon_mount_import::WeaponMountImport;

/// Import of the objects that a spawn places, each as what its entity does not say already.
pub(crate) struct PlacementImport;

impl PlacementImport {
  /// Directory of the files of the whole world's objects, one for each level.
  pub(crate) const DIRECTORY: &'static str = "placements";

  /// File of the objects that are read with their level, in the level's own directory.
  const LEVEL_FILE_NAME: &'static str = "placements";

  /// Bit of `flSwitchOnline`, which lets an object go online.
  const ONLINE_FLAG: u32 = 1 << 1;

  /// Bit of `flSwitchOffline`, which lets an object go offline.
  const OFFLINE_FLAG: u32 = 1 << 2;

  /// Bit of `eTraderFlagInfiniteAmmo`, which keeps the ammo of whoever carries it from running out.
  const INFINITE_AMMO_FLAG: u32 = 1;

  /// Reads each object of `spawn` whose section is one of `entities` into a file of its level: the one that is read
  /// with the level ([`Self::is_level_scoped`]), or the whole world's. An object left out is noted, and so is what a
  /// placement cannot say.
  pub(crate) fn read_all(
    spawn: &XraySpawn,
    entities: &EntitySections<'_>,
    mounts: &WeaponMountImport,
    relations: &RelationImport,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> Vec<DefinitionText> {
    let placed: &SpawnPlacedObjects = &spawn.objects;
    let levels: HashMap<u8, String> = spawn.list_level_names();
    let mut files: BTreeMap<(&str, bool), BTreeMap<PlacementKey, WrittenDefinition>> = BTreeMap::new();
    let mut keys: BTreeSet<PlacementKey> = BTreeSet::new();

    for skipped in &placed.skipped {
      notes.push(DefinitionImportNote::of_section(
        &format!("spawn object {}", skipped.index),
        &format!("is left out: it does not read: {}", skipped.reason),
      ));
    }

    for SpawnPlacedObject { object, level } in &placed.objects {
      let name: &str = &object.header.name;
      let level: Option<&str> = level.and_then(|level| levels.get(&level)).map(String::as_str);

      match Self::read(object, level, &spawn.released, entities, mounts, relations, notes) {
        Ok((_, key, _, _)) if keys.contains(&key) => {
          notes.push(DefinitionImportNote::of_section(
            name,
            &format!("is left out: another object takes the name [placement.{key}]"),
          ));
        }
        Ok((level, key, placement, is_level_scoped)) => {
          keys.insert(key.clone());
          files
            .entry((level, is_level_scoped))
            .or_default()
            .insert(key, placement);
        }
        Err(reason) => notes.push(DefinitionImportNote::of_section(
          name,
          &format!("is left out: {reason}"),
        )),
      }
    }

    files
      .into_iter()
      .map(|((level, is_level_scoped), placements)| {
        let path: String = if is_level_scoped {
          LevelImport::get_path(level, Self::LEVEL_FILE_NAME)
        } else {
          format!("{}/{level}.ltx", Self::DIRECTORY)
        };

        DefinitionText::of_definitions(path, &placements)
      })
      .collect()
  }

  /// Reads the placement of `object` on `level`, with the level, the key, and whether it is read with that level. One
  /// of `released` is left out.
  ///
  /// # Errors
  ///
  /// Returns why the object is left out.
  fn read<'l>(
    object: &AlifeObject,
    level: Option<&'l str>,
    released: &HashMap<String, LevelSpawnRelease>,
    entities: &EntitySections<'_>,
    mounts: &WeaponMountImport,
    relations: &RelationImport,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> Result<(&'l str, PlacementKey, WrittenDefinition, bool), String> {
    let level: &str = level.ok_or("it stands on no level")?;
    let key: PlacementKey = PlacementKey::new(Some(level), &object.header.name).map_err(|error| error.to_string())?;
    let entity: &EntitySection<'_> = entities
      .find(&object.header.section)
      .ok_or_else(|| format!("its section [{}] gives no entity", object.header.section))?;

    match LevelSpawnRelease::find(
      released,
      &object.header.name,
      entity.class == AlifeClass::CseAlifeInventoryBox,
    ) {
      Some(LevelSpawnRelease::RemoveObjects) => return Err(String::from("a new game removes it")),
      Some(LevelSpawnRelease::ReplaceItems) => {
        return Err(String::from(
          "a new game puts another item in its place: place that one by hand",
        ));
      }
      None => {}
    }

    if object.header.has_parent() {
      return Err(String::from(
        "another object holds it: give that one's entity a loadout with it",
      ));
    }

    let header: String = format!("placement.{key}");

    if key
      .as_str()
      .split_once('.')
      .is_some_and(|(_, name)| PlacementDefinition::describe().has_part(name))
    {
      return Err(format!(
        "[{header}] would be a part of a placement, so give the object another name"
      ));
    }

    let placement: WrittenDefinition = Self::write(object, &header, entity, mounts, relations, notes);

    if !placement.get_issues().is_empty() {
      return Err(placement.get_issues().join("; "));
    }

    Self::note_name(object, &header, &key, &entity.class, notes);

    let is_level_scoped: bool = Self::is_level_scoped(&placement, entity);

    Ok((level, key, placement, is_level_scoped))
  }

  /// Writes the placement of `object`, of the header `header`.
  fn write(
    object: &AlifeObject,
    header: &str,
    entity: &EntitySection<'_>,
    mounts: &WeaponMountImport,
    relations: &RelationImport,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> WrittenDefinition {
    let inherited: &AlifeObjectInherited = &object.inherited;
    let mut placement: DefinitionWriter = DefinitionWriter::new::<PlacementDefinition>();

    placement.write("entity", &entity.definition_name);
    placement.write("position", ConfigVector::of(Vec3::from(&object.header.position)));
    placement.write(
      "rotation",
      ConfigVector::of(Vec3::from(&object.header.direction).map(f32::to_degrees)),
    );

    if let Some(part) = inherited.get_abstract() {
      if let Some(switching) = Self::read_switching(inherited, part.flags)
        && switching != EntityImport::read_switching(&entity.class)
      {
        placement.write("switching", switching.get_name());
      }

      CustomDataImport::write(&mut placement, header, &part.custom_data, entity.section, notes);
    }

    let visual: Option<&str> = Self::read_visual(inherited, entity.section);

    if let Some(visual) = visual {
      placement.write("visual", visual);
    }

    PlacedItemImport::write(&mut placement, header, inherited, entity, mounts, notes);
    LightImport::write(&mut placement, header, object, entity.section, visual.is_some(), notes);
    VolumeImport::write(&mut placement, header, inherited, notes);

    if let Some(trader) = inherited.get_trader() {
      if let Err(reason) = Self::write_character(&mut placement, trader, entity.section, relations) {
        notes.push(DefinitionImportNote::of_key(header, "character.faction", reason));
      }

      Self::note_ammo(trader, header, inherited, notes);
    }

    if let Some(creature) = inherited.get_creature()
      && creature.health < SimulationCreature::CREATED_HEALTH
    {
      notes.push(DefinitionImportNote::of_section(
        header,
        &format!(
          "has a health of {} in the spawn, and starts with a full one",
          creature.health
        ),
      ));
    }

    match inherited {
      AlifeObjectInherited::CseAlifeObjectClimable(climable) => match Self::read_ladder(climable) {
        Some(size) => placement.write("ladder.size", ConfigVector::of(size)),
        None => notes.push(DefinitionImportNote::of_key(
          header,
          "ladder",
          "is left out: its climbable has no box with a run and a width",
        )),
      },
      AlifeObjectInherited::CseAlifeInventoryBox(inventory_box)
        if inventory_box.can_take == 0 || inventory_box.is_closed != 0 =>
      {
        notes.push(DefinitionImportNote::of_section(
          header,
          "is closed or takes nothing in the spawn, and opens and takes as any box here",
        ));
      }
      _ => {}
    }

    placement.finish()
  }

  /// Returns the switching that the `flags` of an object hold it to; `None` for one that may go online and offline, so
  /// its entity decides. A smart cover goes online and never offline whatever its flags (`CSE_SmartCover`), so its
  /// entity decides too.
  const fn read_switching(inherited: &AlifeObjectInherited, flags: u32) -> Option<AlifeSwitching> {
    if matches!(inherited, AlifeObjectInherited::SeSmartCover(_)) {
      None
    } else if flags & Self::ONLINE_FLAG == 0 {
      Some(AlifeSwitching::AlwaysOffline)
    } else if flags & Self::OFFLINE_FLAG == 0 {
      Some(AlifeSwitching::AlwaysOnline)
    } else {
      None
    }
  }

  /// Returns the visual of an object, unless it is an item's or a creature's that `section` gives already. A lamp that
  /// stands only in X-Ray's oldest renderer has none.
  fn read_visual<'o>(inherited: &'o AlifeObjectInherited, section: &Section) -> Option<&'o str> {
    if matches!(inherited, AlifeObjectInherited::CseAlifeObjectHangingLamp(lamp) if !lamp.is_spawned_on_r2()) {
      return None;
    }

    let visual: &str = inherited.get_visual()?;
    let model: ObjectVisual = ObjectVisual::of_name(visual)?;
    let is_given: bool = (inherited.get_item().is_some() || inherited.get_creature().is_some())
      && section.get("visual").and_then(ObjectVisual::of_name).as_ref() == Some(&model);

    (!is_given).then_some(visual)
  }

  /// Returns whether the object of `placement`, of `entity`, exists only while its level is played, as a ladder, a
  /// volume, a cover, a door, a lamp and any other prop does.
  ///
  /// Offline life needs items, inventory boxes, creatures and all that it updates, as smart terrains, on every level.
  /// Scripts find what has a story id, its own or its entity's, from every level.
  fn is_level_scoped(placement: &WrittenDefinition, entity: &EntitySection<'_>) -> bool {
    let has_story_id: bool = placement.has_field("story_id") || entity.section.get("story_id").is_some();
    let is_needed_offline: bool = entity.class.is_inventory_item()
      || entity.class.is_creature()
      || entity.class == AlifeClass::CseAlifeInventoryBox
      || EntityImport::read_schedule(&entity.class).is_some();

    placement.has_field("ladder") || !(has_story_id || is_needed_offline)
  }

  /// Returns the sides of the ladder in the first shape of `climable`; `None` when that is no box, or one with less
  /// than two sides, which nobody can climb.
  fn read_ladder(climable: &AlifeObjectClimable) -> Option<Vec3> {
    let Shape::Box(sides) = climable.base.shape.first()? else {
      return None;
    };
    // Diagonal of the box matrix, which `CClimableObject::net_Spawn` takes as half the sides.
    let size: Vec3 = Vec3::new(sides.x_axis.x, sides.y_axis.y, sides.z_axis.z).abs() * 2.0;

    (size.to_array().iter().filter(|side| **side > 0.0).count() > 1).then_some(size)
  }

  /// Notes the name of a smart terrain or a volume that its key changes, since squads and rules find one by it.
  fn note_name(
    object: &AlifeObject,
    header: &str,
    key: &PlacementKey,
    class: &AlifeClass,
    notes: &mut Vec<DefinitionImportNote>,
  ) {
    let name: &str = &object.header.name;

    if key.as_str().split_once('.').is_none_or(|(_, own)| own == name) {
      return;
    }

    if *class == AlifeClass::SeSmartTerrain {
      notes.push(DefinitionImportNote::of_section(
        header,
        &format!("is the smart terrain '{name}', which squads no longer find by that name"),
      ));
    } else if !VolumeImport::get_shapes(&object.inherited).is_empty() {
      notes.push(DefinitionImportNote::of_section(
        header,
        &format!("is the volume '{name}', which rules no longer find by that name"),
      ));
    }
  }

  /// Notes ammo of the `trader` of `inherited` that never runs out where it does here, or the other way round: a
  /// stalker's never does here, and an actor's does.
  fn note_ammo(
    trader: &AlifeObjectTraderAbstract,
    header: &str,
    inherited: &AlifeObjectInherited,
    notes: &mut Vec<DefinitionImportNote>,
  ) {
    let is_infinite: bool = trader.trader_flags & Self::INFINITE_AMMO_FLAG != 0;

    if is_infinite
      == matches!(
        inherited,
        AlifeObjectInherited::SeActor(_) | AlifeObjectInherited::ClearSkySeActor(_)
      )
    {
      notes.push(DefinitionImportNote::of_section(
        header,
        if is_infinite {
          "never runs out of ammo in the spawn, and does here, as an actor"
        } else {
          "runs out of ammo in the spawn, and never does here, as a stalker"
        },
      ));
    }
  }

  /// Writes who `trader` is where a new one of its `section` is not, and its faction of `relations`.
  ///
  /// # Errors
  ///
  /// Returns the reason to note for a faction that is not imported, after the rest is written.
  pub(crate) fn write_character(
    placement: &mut DefinitionWriter,
    trader: &AlifeObjectTraderAbstract,
    section: &Section,
    relations: &RelationImport,
  ) -> Result<(), String> {
    let profile: &str = section
      .get(SimulationCreature::PROFILE_KEY)
      .map_or(SimulationCreature::DEFAULT_PROFILE, str::trim);

    if !trader.character_profile.is_empty() && trader.character_profile != profile {
      placement.write("character.profile", &trader.character_profile);
    }

    if !trader.specific_character.is_empty() {
      placement.write("character.id", &trader.specific_character);
    }

    for (field, value) in [
      ("character.rank", trader.rank),
      ("character.reputation", trader.reputation),
    ] {
      let value: i32 = value.cast_signed();

      if value != ObjectTrader::NO_VALUE {
        placement.write(field, value);
      }
    }

    if let Some(faction) = relations.read_spawned_faction(trader.community_index)? {
      placement.write("character.faction", faction);
    }

    Ok(())
  }
}
