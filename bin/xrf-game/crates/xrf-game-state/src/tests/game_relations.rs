//! Who has which faction and species in a game, and how they regard each other by them.

use std::sync::Arc;

use xrf_character::Characters;
use xrf_collections::HashMap;
use xrf_game_definition::{DefinitionReference, DefinitionValue};
use xrf_game_objects::{
  EntityName, ObjectCreature, ObjectId, ObjectRecord, ObjectRegistry, ObjectTrader, PlacementKey,
};
use xrf_game_relations::{CreatureSpecies, FactionId, RelationPair, Relations};
use xrf_game_serialization::StateReadNote;
use xrf_game_simulation::CharacterPart;
use xrf_game_world::{Persistent, Store};
use xrf_math::glam::Vec3;
use xrf_text::ValueRows;

use crate::fixtures::definition_fixtures::{list_issues, read_definitions};
use crate::fixtures::fixture_states::{self, LEVEL, record, state, static_data_mut};
use crate::spawn::entity::entity_definition::EntityDefinition;
use crate::spawn::entity::game_entities::GameEntities;
use crate::spawn::faction_assignment::FactionAssignment;
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;

const SCALES: &str = "\
[relation_scale.faction]
levels.enemy = { attitude = hostile }
levels.neutral = { from = 0, attitude = neutral }
levels.friend = { from = 1, attitude = friendly }

[relation_scale.species]
levels.enemy = { attitude = hostile }
levels.friend = { from = 1, attitude = friendly }
";

const RELATIONS: &str = "\
[faction.dolg]
regards.freedom = -50

[faction.freedom]
regards.dolg = 7

[faction.monster]
from_others = -9

[species.human]
regards = { human = 1, dog = -1 }

[species.dog]
regards.human = -2
";

const CHARACTERS: &str = r#"<xml>
  <specific_character id="guard"><class>guard</class><community>dolg</community></specific_character>
  <specific_character id="stray"><class>stray</class><community>renegade</community></specific_character>
  <specific_character id="nobody"><class>nobody</class></specific_character>
</xml>"#;

fn read_relations(relations: &str) -> GameDefinitions {
  read_definitions(&format!("{SCALES}\n{relations}"))
}

/// Creates a creature of `entity`, with the `character` of a person.
fn create(objects: &mut ObjectRegistry, entity: &str, character: Option<&str>) -> ObjectId {
  let id: ObjectId = objects
    .create(
      ObjectRecord {
        placement: Some(
          PlacementKey::new(Some("shore"), &format!("{entity}_{}", character.unwrap_or("none"))).expect("a key"),
        ),
        ..record(String::from(entity), entity, Vec3::ZERO)
      },
      Some(*LEVEL),
    )
    .expect("a free slot");

  assert!(objects.set_creature(id, ObjectCreature { health: 1.0 }));

  if let Some(character) = character {
    assert!(objects.set_trader(
      id,
      ObjectTrader {
        profile: String::from("default"),
        character: Some(String::from(character)),
        rank: None,
        reputation: None,
        is_infinite_ammo: false,
      }
    ));
  }

  id
}

#[test]
fn gives_each_person_and_squad_the_faction_of_its_placement_then_its_character_then_its_entity() {
  let definitions: GameDefinitions = read_relations(RELATIONS);
  let characters: Arc<Characters> = fixture_states::characters(CHARACTERS, "<xml></xml>");
  let of_faction = |faction: &str| EntityDefinition {
    faction: Some(DefinitionReference::parse(faction).expect("a name")),
    ..EntityDefinition::default()
  };
  let entities: GameEntities = GameEntities::new([
    (EntityName::new("pack"), of_faction("monster")),
    (EntityName::new("trader"), of_faction("freedom")),
    (EntityName::new("flag"), of_faction("freedom")),
  ]);
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let placed: ObjectId = create(&mut objects, "stalker", Some("guard"));
  let guard: ObjectId = create(&mut objects, "trader", Some("guard"));
  let stray: ObjectId = create(&mut objects, "trader", Some("stray"));
  let nobody: ObjectId = create(&mut objects, "trader", Some("nobody"));
  let dog: ObjectId = create(&mut objects, "dog", None);
  let [pack, flag]: [ObjectId; 2] = ["pack", "flag"].map(|entity| {
    objects
      .create(record(String::from(entity), entity, Vec3::ZERO), Some(*LEVEL))
      .expect("a free slot")
  });

  assert!(objects.form_group(pack, None));

  let characters_placed: HashMap<PlacementKey, CharacterPart> = [(
    PlacementKey::new(Some("shore"), "stalker_guard").expect("a key"),
    CharacterPart {
      faction: Some(DefinitionReference::parse("freedom").expect("a name")),
      ..CharacterPart::default()
    },
  )]
  .into_iter()
  .collect();
  let assignment: FactionAssignment<'_> = FactionAssignment {
    relations: &definitions.relations,
    entities: &entities,
    characters: &characters,
  };
  let factions: Store<FactionId, Persistent> = assignment.assign_all(&objects, &characters_placed);

  assert_eq!(
    [placed, guard, stray, nobody, dog, pack, flag]
      .map(|id| definitions.relations.factions.get_name(*factions.get(id)?)),
    [
      Some("freedom"),
      Some("dolg"),
      // Its character is of a faction that nothing declares, which its entity's does not replace.
      None,
      Some("freedom"),
      None,
      Some("monster"),
      // Neither a creature nor a squad.
      None,
    ]
  );
  assert_eq!(assignment.find(&objects, stray, None), Err("renegade"));
}

#[test]
fn judges_by_factions_where_both_have_one_and_by_species_otherwise() {
  let definitions: GameDefinitions = read_relations(RELATIONS);
  let table = &definitions.relations.species;
  let species = |name: &str| table.find(name).expect("a species");
  let faction = |name: &str| definitions.relations.factions.find(name).expect("a faction");
  let mut game: GameState = state();
  let objects: &mut ObjectRegistry = &mut game.world.objects;
  let [guard, rebel, dog, pack, crow]: [ObjectId; 5] =
    ["guard", "rebel", "dog", "pack", "crow"].map(|entity| create(objects, entity, None));

  for (id, name) in [(guard, "dolg"), (rebel, "freedom"), (pack, "monster")] {
    game.world.stores.factions.insert(id, faction(name), 0);
  }

  let data = static_data_mut(&mut game);

  data.creature_species = Arc::new(CreatureSpecies::new(
    table,
    [("guard", "human"), ("rebel", "human"), ("dog", "dog"), ("crow", "bird")]
      .map(|(entity, name)| (EntityName::new(entity), String::from(name))),
  ));
  data.relations = Arc::clone(&definitions.relations);

  assert_eq!(
    ValueRows::list(&*data.creature_species).expect("the values"),
    [r#"["dog"] = "dog""#, r#"["guard"] = "human""#, r#"["rebel"] = "human""#],
    "exported by name, without the one that nothing declares"
  );

  let relations: Relations<'_> = game.get_relations();
  let find = |holder: ObjectId, target: ObjectId| {
    relations
      .find(holder, target)
      .map(|relation| (relation.value, relation.level.name.as_str()))
  };

  assert_eq!(find(guard, rebel), Some((-50.0, "enemy")));
  assert_eq!(find(rebel, guard), Some((7.0, "friend")));
  assert_eq!(find(guard, pack), Some((-9.0, "enemy")), "a person and a squad");
  assert_eq!(find(guard, dog), Some((-1.0, "enemy")));
  assert_eq!(find(dog, guard), Some((-2.0, "enemy")));
  assert_eq!(find(dog, pack), None, "a squad has no species");
  assert_eq!(find(crow, guard), None, "neither a faction nor a species");
  assert_eq!(
    relations.find_pair(guard, rebel),
    Some(RelationPair::Factions(faction("dolg"), faction("freedom")))
  );
  assert_eq!(
    relations.find_pair(guard, dog),
    Some(RelationPair::Species(species("human"), species("dog")))
  );
}

#[test]
fn takes_people_without_a_faction_for_neutral_and_never_judges_them_by_species() {
  let definitions: GameDefinitions = read_relations(RELATIONS);
  let mut game: GameState = state();
  let objects: &mut ObjectRegistry = &mut game.world.objects;
  let [guard, stray, other] = ["guard", "stray", "nobody"].map(|name| create(objects, "stalker", Some(name)));
  let dog: ObjectId = create(objects, "dog", None);
  let dolg: FactionId = definitions.relations.factions.find("dolg").expect("a faction");

  game.world.stores.factions.insert(guard, dolg, 0);

  let data = static_data_mut(&mut game);

  data.creature_species = Arc::new(CreatureSpecies::new(
    &definitions.relations.species,
    [("stalker", "human"), ("dog", "dog")].map(|(entity, name)| (EntityName::new(entity), String::from(name))),
  ));
  data.relations = Arc::clone(&definitions.relations);

  let find = |game: &GameState, holder: ObjectId, target: ObjectId| {
    game
      .get_relations()
      .find(holder, target)
      .map(|relation| (relation.value, relation.level.name.clone()))
  };
  let neutral = Some((0.0, String::from("neutral")));

  for (holder, target) in [(guard, stray), (stray, guard), (stray, other)] {
    assert_eq!(find(&game, holder, target), neutral);
  }

  assert_eq!(find(&game, dog, stray), Some((-2.0, String::from("enemy"))));

  static_data_mut(&mut game).relations =
    read_relations("[species.human]\nregards.human = 1\n[species.dog]\n").relations;

  assert_eq!(
    find(&game, stray, other),
    Some((1.0, String::from("friend"))),
    "a game without factions has species alone"
  );
}

#[test]
fn keeps_factions_by_name_through_a_save_and_while_offline_until_the_object_is_released() {
  let mut game: GameState = state();
  let definitions: GameDefinitions = read_relations("[faction.dolg]\n[faction.freedom]\n");
  let [first, second]: [ObjectId; 2] = [1, 2].map(ObjectId::of_index);

  static_data_mut(&mut game).relations = Arc::clone(&definitions.relations);

  for (id, name) in [(first, "dolg"), (second, "freedom")] {
    let faction: FactionId = definitions.relations.factions.find(name).expect("a faction");

    game.world.stores.factions.insert(id, faction, 0);
    assert!(game.world.objects.set_trader(
      id,
      ObjectTrader {
        profile: String::from("default"),
        character: None,
        rank: None,
        reputation: None,
        is_infinite_ammo: false,
      }
    ));
  }

  let body: Vec<u8> = game
    .take_saved()
    .encode(&game.static_data.get_state_keys())
    .expect("a save");
  let mut loading: GameState = state();

  // The one before it moves the index of 'freedom', and 'dolg' is gone.
  static_data_mut(&mut loading).relations =
    read_relations("[faction.army]\n[faction.bandit]\n[faction.freedom]\n").relations;

  let (saved, notes): (GameSaved, Vec<StateReadNote>) = loading.read_saved(&body).expect("a body");

  loading.load_saved(saved).expect("loaded");

  assert_eq!(notes.len(), 1, "{notes:?}");
  assert_eq!(loading.get_relations().get_faction_name(first), None);
  assert_eq!(loading.get_relations().get_faction_name(second), Some("freedom"));
  assert_eq!(
    loading.get_relations().find_pair(first, second),
    Some(RelationPair::NoFaction),
    "one whose faction is gone is still a person"
  );

  game.world.objects.bring_online(first, 0);
  game.world.objects.take_offline(first);

  assert_eq!(game.get_relations().get_faction_name(first), Some("dolg"));
  assert!(game.release(first));
  assert_eq!(game.get_relations().get_faction_name(first), None);
}

#[test]
fn refuses_a_creature_an_entity_and_a_placement_of_an_undeclared_kind() {
  let issues: Vec<String> = list_issues(&format!(
    "{SCALES}\n{RELATIONS}\n[creature.dog]\ntype = monster\nspecies = dgo\n[entity.pack]\nfaction = monsters\n\
     [entity.flag]\nfaction = dolg\n[entity.hound]\ncreature = dog\nfaction = dolg\n[entity.guard]\ncreature = dog\n\
     [placement.shore.guard]\nentity = guard\nposition = 0, 0, 0\ncharacter.faction = dogl\n"
  ));

  for told in [
    "[creature.dog] species: nothing declares [species.dgo]",
    "[entity.pack] faction: nothing declares [faction.monsters]; did you mean 'monster'?",
    "[placement.shore.guard] character.faction: nothing declares [faction.dogl]; did you mean 'dolg'?",
    "[entity.flag]: names a faction and is neither a creature nor a squad, so it has none",
    "[entity.hound]: names a faction and is neither an actor nor a stalker, so others judge it as a person",
  ] {
    assert!(issues.iter().any(|issue| issue.contains(told)), "{told}: {issues:#?}");
  }
}
