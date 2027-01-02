use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_game_alife::AlifeSwitching;
use xrf_game_config::ConfigFile;
use xrf_game_contract::{CreatureType, CreatureTypes, ItemType};
use xrf_game_definition::DefinitionLoader;
use xrf_game_graph::{GraphLevel, WorldGraph};
use xrf_game_inventory::{ItemDefinition, ItemDefinitions, ItemPart, SlotDefinitions};
use xrf_game_movement::MovementLadder;
use xrf_game_objects::{EntityName, ObjectSwitching, ObjectVisual, Placement, PlacementKey};
use xrf_game_simulation::CharacterPart;
use xrf_game_volumes::LevelVolume;
use xrf_game_weapons::{DefinedWeapon, WeaponDefinitions};
use xrf_math::glam::Vec3;

use crate::model::arrival::game_arrival_object::GameArrivalObject;
use crate::spawn::definition_levels::DefinitionLevels;
use crate::spawn::entity::game_entities::GameEntities;
use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::game_placements::GamePlacements;
use crate::spawn::placement::placement_definition::PlacementDefinition;
use crate::spawn::placement::placement_lights::PlacementLights;
use crate::spawn::story_object::StoryObject;

/// Objects that a tree's definitions place in the levels, by name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlacementDefinitions {
  placements: BTreeMap<String, PlacementDefinition>,
}

impl PlacementDefinitions {
  /// Failure of a placement whose name is not of a level and one of its own.
  const NAME_FAILURE: &'static str = "is not named by its level and one name of its own, as [placement.zaton.old_camp] \
    is; that name is none of 'character', 'item', 'ladder', 'light' and 'volume', which are parts of a placement";

  /// Reads the placements of the whole world from `loader`, of one of `entities` each, which `items` with their
  /// `slots`, `weapons` and `creatures` tell more of. A ladder is a failure, as it is read with its level.
  pub(crate) fn read(
    loader: &mut DefinitionLoader,
    entities: &GameEntities,
    slots: &SlotDefinitions,
    items: &ItemDefinitions,
    weapons: &WeaponDefinitions,
    creatures: &CreatureTypes,
  ) -> Self {
    let placements: BTreeMap<String, PlacementDefinition> = loader.read();
    let mut smart_terrains: BTreeMap<&str, &str> = BTreeMap::new();

    for (name, placement) in &placements {
      let entity: EntityName = EntityName::new(placement.entity.get_name());

      if DefinitionLevels::split_name(name).is_none() {
        loader.push_definition_failure::<PlacementDefinition>(name, Self::NAME_FAILURE);
      }

      if placement.ladder.is_some() {
        loader.push_failure::<PlacementDefinition>(
          name,
          "ladder",
          "is read with its level: put the placement in a file under definitions\\levels\\<level>\\",
        );
      }

      if entities.get_smart_terrains().contains(&entity)
        && let Some((_, own_name)) = DefinitionLevels::split_name(name)
        && let Some(other) = smart_terrains.insert(own_name, name)
      {
        loader.push_failure::<PlacementDefinition>(
          name,
          "entity",
          format!("is a smart terrain, and so is [placement.{other}] of the same name, by which squads find one"),
        );
      }

      Self::check(loader, name, placement, slots, items, weapons, creatures);
    }

    Self::check_story_ids(loader, &placements, &Self::default());

    Self { placements }
  }

  /// Reads the placements that `loader` has in the files of `level` alone, beside those of the whole world in
  /// `definitions`. What must be there while another level is played is a failure.
  pub(crate) fn read_level(loader: &mut DefinitionLoader, level: &str, definitions: &GameDefinitions) -> Self {
    let placements: BTreeMap<String, PlacementDefinition> = loader.read();

    for (name, placement) in &placements {
      match DefinitionLevels::split_name(name) {
        None => loader.push_definition_failure::<PlacementDefinition>(name, Self::NAME_FAILURE),
        Some((on, _)) if on != level => loader.push_definition_failure::<PlacementDefinition>(
          name,
          format!("is on the level '{on}', but stands in the files of '{level}'"),
        ),
        Some(_) if definitions.placements.placements.contains_key(name) => loader
          .push_definition_failure::<PlacementDefinition>(
            name,
            "is among the placements of the whole world too: name one of them otherwise",
          ),
        Some(_) => {}
      }

      Self::check_level_scope(loader, name, placement, definitions);
      Self::check(
        loader,
        name,
        placement,
        &definitions.slots,
        &definitions.items,
        &definitions.weapons,
        &definitions.creatures.types,
      );
    }

    Self::check_story_ids(loader, &placements, &definitions.placements);

    Self { placements }
  }

  /// Returns the number of placements.
  pub fn len(&self) -> usize {
    self.placements.len()
  }

  pub fn is_empty(&self) -> bool {
    self.placements.is_empty()
  }

  /// Adds the objects in the levels of `graph` to `placed`. Those on a level that it lacks are left out, with a line
  /// for the level.
  pub(crate) fn place(&self, graph: &WorldGraph, placed: &mut GamePlacements) {
    let mut levels: DefinitionLevels<'_> = DefinitionLevels::new(graph);

    for (name, definition) in &self.placements {
      let Some((level_name, own_name)) = DefinitionLevels::split_name(name) else {
        continue;
      };
      let Some(level): Option<&GraphLevel> = levels.find(level_name) else {
        continue;
      };
      let added: XrfResult<PlacementKey> =
        definition
          .create_placement(own_name, level, graph)
          .and_then(|placement: Placement| {
            let key: PlacementKey = placement.key.clone();

            placed.placements.add(placement).map(|()| key)
          });

      match added {
        Ok(key) => placed.parts.add(&key, definition),
        Err(error) => placed.left_out.push(format!("[placement.{name}] is left out: {error}")),
      }
    }

    placed.left_out.extend(levels.describe_unknown::<PlacementDefinition>());
  }

  /// Creates the ladders of the objects on `level`, in the order of their names.
  pub(crate) fn create_ladders(&self, level: &str) -> Vec<MovementLadder> {
    self
      .placements
      .iter()
      .filter_map(|(name, placement)| {
        let (_, own_name) = DefinitionLevels::split_name(name)?;

        placement.create_ladder(PlacementKey::new(Some(level), own_name).ok()?)
      })
      .collect()
  }

  /// Creates the lights that the objects give, by the keys of those objects.
  pub(crate) fn create_lights(&self) -> PlacementLights {
    PlacementLights::new(self.placements.iter().filter_map(|(name, placement)| {
      let (level, own_name) = DefinitionLevels::split_name(name)?;

      Some((
        PlacementKey::new(Some(level), own_name).ok()?,
        placement.create_light()?,
      ))
    }))
  }

  /// Creates the volumes of the objects on `level`, in the order of their names.
  pub(crate) fn create_volumes(&self, level: &str) -> impl Iterator<Item = LevelVolume> {
    self.placements.iter().filter_map(move |(name, placement)| {
      let (_, own_name) =
        DefinitionLevels::split_name(name).filter(|(on, _)| *on == level && placement.volume.is_some())?;

      placement.create_volume(PlacementKey::new(Some(level), own_name).ok()?)
    })
  }

  /// Lists the names that objects have in the world, their story ids.
  pub(crate) fn list_story_ids(&self) -> impl Iterator<Item = &str> {
    self
      .placements
      .values()
      .filter_map(|placement| Some(placement.story_id.as_deref()?.trim()))
  }

  /// Lists the names of the objects that have a volume, without their levels.
  pub(crate) fn list_volumes(&self) -> impl Iterator<Item = &str> {
    self
      .placements
      .iter()
      .filter(|(_, placement)| placement.volume.is_some())
      .filter_map(|(name, _)| Some(DefinitionLevels::split_name(name)?.1))
  }

  /// Lists what each placement that chooses a visual or gives light is drawn with, after the switching of its object,
  /// the placement's or else that of its entity in `entities`, and its position in engine space. `items` tells which
  /// show what is fitted to them.
  pub(crate) fn list_arrivals(
    &self,
    entities: &GameEntities,
    items: &ItemDefinitions,
  ) -> impl Iterator<Item = (ObjectSwitching, Vec3, GameArrivalObject)> {
    self.placements.values().filter_map(|placement| {
      let entity: EntityName = EntityName::new(placement.entity.get_name());
      let object: GameArrivalObject = GameArrivalObject {
        visual: placement
          .visual
          .as_deref()
          .and_then(ObjectVisual::of_name)
          .map(|visual| visual.name),
        light: placement.create_light().map(Arc::new),
        creature_type: None,
        is_animated: items.has_appearance(&entity),
      };

      if !object.is_visible() {
        return None;
      }

      let switching: AlifeSwitching = placement.switching.unwrap_or_else(|| {
        entities
          .get(&entity)
          .map(|entity| entity.alife.switching)
          .unwrap_or_default()
      });

      Some((switching.into(), placement.position, object))
    })
  }

  /// Reports a placement in the files of a level whose entity, of `definitions`, offline life needs on every level.
  fn check_level_scope(
    loader: &mut DefinitionLoader,
    name: &str,
    placement: &PlacementDefinition,
    definitions: &GameDefinitions,
  ) {
    let entity: EntityName = EntityName::new(placement.entity.get_name());

    if definitions.items.get(&entity).is_some()
      || definitions.entities.get(&entity).is_some_and(|entity| {
        entity.creature.is_some()
          || entity.is_inventory_box
          || entity.is_smart_terrain
          || entity.alife.schedule.is_some()
      })
    {
      loader.push_failure::<PlacementDefinition>(
        name,
        "entity",
        "is an item, a creature, a box, a smart terrain or another entity with an 'alife.schedule', which is there on \
         every level: put it in a file under definitions\\placements\\",
      );
    }
  }

  /// Reports what the parts of `placement` say that its entity, an item of `items` with places in `slots`, a weapon of
  /// `weapons` or a creature of `creatures`, has no place for.
  fn check(
    loader: &mut DefinitionLoader,
    name: &str,
    placement: &PlacementDefinition,
    slots: &SlotDefinitions,
    items: &ItemDefinitions,
    weapons: &WeaponDefinitions,
    creatures: &CreatureTypes,
  ) {
    let entity: EntityName = EntityName::new(placement.entity.get_name());
    let item: Option<&ItemDefinition> = items.get(&entity);
    let creature: Option<CreatureType> = creatures.get(&entity);

    Self::check_item(loader, name, placement, item, weapons.get(&entity));
    Self::check_fitted(loader, name, placement, slots, items);
    Self::check_character(loader, name, placement, creature);
    Self::check_ladder(loader, name, placement, item.is_some());
    Self::check_light(loader, name, placement, creature.is_some());
    Self::check_switching(loader, name, placement);
    Self::check_visual(loader, name, placement);
    Self::check_custom_data(loader, name, placement);
    Self::check_shapes(loader, name, placement);
  }

  /// Reports each story id that another of `placements`, or one of `others`, has too.
  fn check_story_ids(loader: &mut DefinitionLoader, placements: &BTreeMap<String, PlacementDefinition>, others: &Self) {
    let mut story_ids: BTreeMap<&str, &str> = others
      .placements
      .iter()
      .filter_map(|(name, placement)| Some((placement.story_id.as_deref()?.trim(), name.as_str())))
      .collect();

    for (name, placement) in placements {
      if let Some(story_id) = placement.story_id.as_deref().map(str::trim)
        && let Some(other) = story_ids.insert(story_id, name)
      {
        loader.push_failure::<PlacementDefinition>(
          name,
          "story_id",
          format!("'{story_id}' is the story id of [placement.{other}] too"),
        );
      }
    }
  }

  /// Reports what the `item` part tells that `item` and its `weapon` have no place for.
  fn check_item(
    loader: &mut DefinitionLoader,
    name: &str,
    placement: &PlacementDefinition,
    item: Option<&ItemDefinition>,
    weapon: Option<&DefinedWeapon>,
  ) {
    let ItemPart {
      condition,
      rounds,
      fitted: _,
    } = &placement.item;
    let entity: &str = placement.entity.get_name();
    let is_loaded: bool =
      item.is_some_and(|item| matches!(item.r#type, ItemType::Ammo | ItemType::Firearm | ItemType::Launcher));

    if condition.is_some() && item.is_none() {
      loader.push_failure::<PlacementDefinition>(
        name,
        "item.condition",
        format!("is for an item, which '{entity}' is not"),
      );
    }

    if rounds.is_some() && !is_loaded {
      loader.push_failure::<PlacementDefinition>(
        name,
        "item.rounds",
        format!("is for a weapon or ammo, which '{entity}' is not"),
      );
    }

    if let Some(rounds) = *rounds
      && let Some(most) = item
        .and_then(|item| item.box_size)
        .or_else(|| weapon.and_then(|weapon| Some(weapon.definition.gun.as_ref()?.magazine_size)))
      && rounds > most
    {
      loader.push_failure::<PlacementDefinition>(
        name,
        "item.rounds",
        format!("is {rounds}, and '{entity}' holds {most}"),
      );
    }
  }

  /// Reports each entity fitted to the placed one that is no item of `items`, and each that no place in the `slots` of
  /// the placed one is left for.
  fn check_fitted(
    loader: &mut DefinitionLoader,
    name: &str,
    placement: &PlacementDefinition,
    slots: &SlotDefinitions,
    items: &ItemDefinitions,
  ) {
    const PATH: &str = "item.fitted";

    let entity: &str = placement.entity.get_name();
    let mut fitted: Vec<(&str, &ItemDefinition)> = Vec::new();

    for reference in &placement.item.fitted {
      let part: &str = reference.get_name();

      match items.get(&EntityName::new(part)) {
        Some(item) => fitted.push((part, item)),
        None if loader.is_declared(reference) => {
          loader.push_failure::<PlacementDefinition>(name, PATH, format!("names '{part}', an entity that is no item"));
        }
        None => {}
      }
    }

    if fitted.is_empty() {
      return;
    }

    let Some(holder) = items
      .get(&EntityName::new(entity))
      .filter(|holder| !holder.slots.is_empty() && holder.container.is_none())
    else {
      loader.push_failure::<PlacementDefinition>(
        name,
        PATH,
        format!("is for an item with slots and no container, which '{entity}' is not"),
      );

      return;
    };

    for index in slots.list_unfitted(holder, fitted.iter().map(|(_, item)| *item)) {
      loader.push_failure::<PlacementDefinition>(
        name,
        PATH,
        format!("has '{}', for which '{entity}' has no place left", fitted[index].0),
      );
    }
  }

  /// Reports a character of what is no actor and no stalker, by its creature `type`.
  fn check_character(
    loader: &mut DefinitionLoader,
    name: &str,
    placement: &PlacementDefinition,
    r#type: Option<CreatureType>,
  ) {
    if placement.character != CharacterPart::default()
      && !matches!(r#type, Some(CreatureType::Actor | CreatureType::Stalker))
    {
      loader.push_failure::<PlacementDefinition>(
        name,
        "character",
        format!(
          "is for an actor or a stalker, which '{}' is not",
          placement.entity.get_name()
        ),
      );
    }
  }

  /// Reports a ladder that has no width or no length, and one that is an item too, which would leave it when taken.
  fn check_ladder(loader: &mut DefinitionLoader, name: &str, placement: &PlacementDefinition, is_item: bool) {
    let Some(ladder) = placement.ladder else {
      return;
    };

    if is_item {
      loader.push_failure::<PlacementDefinition>(
        name,
        "ladder",
        format!(
          "is on '{}', an item, which could be taken away",
          placement.entity.get_name()
        ),
      );
    }

    if ladder.size.to_array().iter().filter(|side| **side == 0.0).count() > 1 {
      loader.push_failure::<PlacementDefinition>(name, "ladder.size", "needs two sides above 0, its run and its width");
    }
  }

  /// Reports a light on a bone where there is no visual, or of a creature, whose moving bones a light does not follow.
  fn check_light(loader: &mut DefinitionLoader, name: &str, placement: &PlacementDefinition, is_creature: bool) {
    let refusal: &str = if is_creature {
      "is of a creature, whose bones a light does not follow"
    } else {
      "is a bone of the visual, and it has none"
    };

    if let Some(light) = &placement.light
      && (is_creature || placement.visual.is_none())
    {
      let bones = [
        ("light.bone", light.bone.as_ref()),
        (
          "light.ambient.bone",
          light.ambient.as_ref().and_then(|ambient| ambient.bone.as_ref()),
        ),
      ];

      for (field, _) in bones.into_iter().filter(|(_, bone)| bone.is_some()) {
        loader.push_failure::<PlacementDefinition>(name, field, refusal);
      }
    }
  }

  /// Reports the switching of a group, which only a squad has.
  fn check_switching(loader: &mut DefinitionLoader, name: &str, placement: &PlacementDefinition) {
    if placement.switching == Some(AlifeSwitching::Group) {
      loader.push_failure::<PlacementDefinition>(name, "switching", "is for a squad, which a placement never is");
    }
  }

  /// Reports a visual that names no model.
  fn check_visual(loader: &mut DefinitionLoader, name: &str, placement: &PlacementDefinition) {
    if placement
      .visual
      .as_deref()
      .is_some_and(|visual| ObjectVisual::of_name(visual).is_none())
    {
      loader.push_failure::<PlacementDefinition>(name, "visual", "names no model");
    }
  }

  /// Reports custom data that does not parse, and a story id in it, which has a field of its own.
  fn check_custom_data(loader: &mut DefinitionLoader, name: &str, placement: &PlacementDefinition) {
    if placement.custom_data.is_empty() {
      return;
    }

    match ConfigFile::parse(name, &placement.custom_data.join("\n")) {
      Ok(config) if StoryObject::read_story_id(&config).is_some() => loader.push_failure::<PlacementDefinition>(
        name,
        "custom_data",
        "gives a story id: write it as the placement's story_id",
      ),
      Ok(_) => {}
      Err(error) => {
        loader.push_failure::<PlacementDefinition>(name, "custom_data", format!("does not parse: {error}"));
      }
    }
  }

  /// Reports each shape that is not one of a ball and a box, and a ball that is turned.
  fn check_shapes(loader: &mut DefinitionLoader, name: &str, placement: &PlacementDefinition) {
    let shapes = placement.volume.iter().flat_map(|volume| &volume.shapes);

    for (number, shape) in (1..).zip(shapes) {
      if shape.create_shape().is_none() {
        loader.push_failure::<PlacementDefinition>(
          name,
          &format!("volume.shapes.{number}"),
          "takes either a radius or a size",
        );
      }

      if shape.radius.is_some() && shape.rotation != Vec3::ZERO {
        loader.push_failure::<PlacementDefinition>(
          name,
          &format!("volume.shapes.{number}.rotation"),
          "is for a box, and a ball is the same however it is turned",
        );
      }
    }
  }
}
