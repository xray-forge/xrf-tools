use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_game_alife::AlifeSwitching;
use xrf_game_config::ConfigFile;
use xrf_game_contract::{CreatureType, CreatureTypes, ItemType};
use xrf_game_definition::{DefinitionChoice, DefinitionLoader};
use xrf_game_graph::{GraphLevel, WorldGraph};
use xrf_game_inventory::{ItemDefinition, ItemDefinitions, ItemPart};
use xrf_game_objects::{EntityName, ObjectVisual, Placement, PlacementKey};
use xrf_game_simulation::CharacterPart;
use xrf_game_weapons::{DefinedWeapon, WeaponDefinitions};
use xrf_math::glam::Vec3;
use xrf_text::EditDistance;

use crate::spawn::entity::game_entities::GameEntities;
use crate::spawn::game_placements::GamePlacements;
use crate::spawn::placement::placement_definition::PlacementDefinition;
use crate::spawn::story_object::StoryObject;

/// Objects that a tree's definitions place in the levels, by name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlacementDefinitions {
  placements: BTreeMap<String, PlacementDefinition>,
}

impl PlacementDefinitions {
  /// Reads every placement of `loader`, of one of `entities` each, which `items`, `weapons` and
  /// `creatures` tell more of.
  pub(crate) fn read(
    loader: &mut DefinitionLoader,
    entities: &GameEntities,
    items: &ItemDefinitions,
    weapons: &WeaponDefinitions,
    creatures: &CreatureTypes,
  ) -> Self {
    let placements: BTreeMap<String, PlacementDefinition> = loader.read();
    let mut story_ids: BTreeMap<&str, &str> = BTreeMap::new();
    let mut smart_terrains: BTreeMap<&str, &str> = BTreeMap::new();

    for (name, placement) in &placements {
      if Self::split_name(name).is_none() {
        loader.push_definition_failure::<PlacementDefinition>(
          name,
          "is not named by its level and one name of its own, as [placement.zaton.old_camp] is; that name is none of \
           'character', 'item', 'ladder' and 'volume', which are parts of a placement",
        );
      }

      if let Some(story_id) = placement.story_id.as_deref().map(str::trim)
        && let Some(other) = story_ids.insert(story_id, name)
      {
        loader.push_failure::<PlacementDefinition>(
          name,
          "story_id",
          format!("'{story_id}' is the story id of [placement.{other}] too"),
        );
      }

      let entity: EntityName = EntityName::new(placement.entity.get_name());

      if entities.get_smart_terrains().contains(&entity)
        && let Some((_, own_name)) = Self::split_name(name)
        && let Some(other) = smart_terrains.insert(own_name, name)
      {
        loader.push_failure::<PlacementDefinition>(
          name,
          "entity",
          format!("is a smart terrain, and so is [placement.{other}] of the same name, by which squads find one"),
        );
      }

      Self::check_item(loader, name, placement, items.get(&entity), weapons.get(&entity));
      Self::check_character(loader, name, placement, creatures.get(&entity));
      Self::check_ladder(loader, name, placement, items.get(&entity).is_some());
      Self::check_switching(loader, name, placement);
      Self::check_visual(loader, name, placement);
      Self::check_custom_data(loader, name, placement);
      Self::check_shapes(loader, name, placement);
    }

    Self { placements }
  }

  /// Places the objects in the levels of `graph`. Those on a level that it lacks are left out, with a line for the
  /// level.
  pub fn place(&self, graph: &WorldGraph) -> GamePlacements {
    let levels: BTreeMap<String, &GraphLevel> = graph
      .get_levels()
      .iter()
      .map(|level| (String::from(EntityName::new(&level.name).as_str()), level))
      .collect();
    let mut unknown_levels: BTreeMap<&str, usize> = BTreeMap::new();
    let mut placed: GamePlacements = GamePlacements::default();

    for (name, definition) in &self.placements {
      let Some((level_name, own_name)) = Self::split_name(name) else {
        continue;
      };
      let Some(level) = levels.get(level_name) else {
        *unknown_levels.entry(level_name).or_default() += 1;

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

    placed.left_out.extend(
      unknown_levels
        .into_iter()
        .map(|(level, count)| Self::describe_unknown_level(graph, level, count)),
    );

    placed
  }

  /// Splits the `name` of a placement into its level's and its own; `None` when it is not of those two.
  fn split_name(name: &str) -> Option<(&str, &str)> {
    name.split_once('.').filter(|(_, own_name)| !own_name.contains('.'))
  }

  /// Describes the `count` placements on `level`, which `graph` lacks.
  fn describe_unknown_level(graph: &WorldGraph, level: &str, count: usize) -> String {
    let closest: String = EditDistance::find_closest(level, graph.get_levels().iter().map(|known| known.name.as_str()))
      .map(|closest| format!("; did you mean '{closest}'?"))
      .unwrap_or_default();

    format!("[placement.{level}.*] is left out, {count} in all: the world graph has no level '{level}'{closest}")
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
      addons,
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
        .or_else(|| weapon.map(|weapon| weapon.definition.magazine_size))
      && rounds > most
    {
      loader.push_failure::<PlacementDefinition>(
        name,
        "item.rounds",
        format!("is {rounds}, and '{entity}' holds {most}"),
      );
    }

    for addon in addons {
      let is_taken: bool = weapon.is_some_and(|weapon| {
        weapon
          .addons
          .slots
          .iter()
          .any(|slot| slot.kind == addon.get_kind() && slot.status.is_fitted(true))
      });

      if !is_taken {
        loader.push_failure::<PlacementDefinition>(
          name,
          "item.addons",
          format!("has a '{}', which '{entity}' does not take", addon.get_name()),
        );
      }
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
