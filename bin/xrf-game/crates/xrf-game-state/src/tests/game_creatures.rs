//! Creatures made in play by the rule every creature is made by: a stalker becomes a trader of its section's profile,
//! picked a specific character from the game seed and dressed in its visual, then given a PDA and its character's
//! supplies, which come online with it; a monster gets its health and visual alone.

use std::sync::Arc;

use xrf_game_inventory::{ItemConfig, ItemConfigs};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry, ObjectVisual};
use xrf_game_simulation::SimulationCreature;
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::fixtures::fixture_states::{self, LEVEL, record, state, static_data_mut};
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;

/// One novice, who carries two medkits.
const CHARACTERS: &str = r#"<xml>
  <specific_character id="sim_novice">
    <class>novice</class><visual>actors\novice</visual><rank>10</rank><reputation>0</reputation>
    <supplies>[spawn] \n medkit = 2</supplies>
  </specific_character>
</xml>"#;

/// The profile a novice stalker's section names.
const PROFILES: &str = r#"<xml><character id="stalker_novice"><class>novice</class></character></xml>"#;

/// A game knowing the novice and the PDA and medkit sections.
fn game() -> GameState {
  let mut game: GameState = state();

  let configs: &mut GameStaticData = static_data_mut(&mut game);

  configs.characters = fixture_states::characters(CHARACTERS, PROFILES);
  configs.items = Arc::new(ItemConfigs::new([
    (String::from("device_pda"), ClsId::DPda, ItemConfig::default()),
    (String::from("medkit"), ClsId::SFood, ItemConfig::default()),
  ]));

  game
}

/// Creates an offline object of `class` in play on the test level, as a spawn command creates one before making it.
fn create(objects: &mut ObjectRegistry, (section, class): (&str, ClsId)) -> ObjectId {
  objects
    .create(
      record(String::from(section), class, Vec3::ZERO, ObjectRecord::NO_SPAWN_ID),
      Some(LEVEL),
    )
    .expect("an id")
}

/// Returns the sections `owner` holds, in order.
fn held(objects: &ObjectRegistry, owner: ObjectId) -> Vec<String> {
  objects
    .get_children(owner)
    .iter()
    .filter_map(|id| objects.get_records().get(*id))
    .map(|record| record.section.clone())
    .collect()
}

#[test]
fn makes_a_stalker_a_trader_of_its_profile_in_its_characters_visual_holding_its_supplies() {
  let mut game: GameState = game();
  let stalker: ObjectId = create(&mut game.world.objects, ("sim_stalker_novice", ClsId::AiStlS));
  let creature: SimulationCreature = SimulationCreature {
    visual: ObjectVisual::of_name("actors\\stalker_neutral"),
    profile: String::from("stalker_novice"),
  };

  assert_eq!(game.make_creature(stalker, &creature), Vec::<String>::new());

  let objects: &ObjectRegistry = &game.world.objects;

  assert_eq!(
    objects.get_creatures().get(stalker).map(|creature| creature.health),
    Some(1.0)
  );
  assert_eq!(
    objects.get_traders().get(stalker).map(|trader| (
      trader.profile.as_str(),
      trader.character.as_deref(),
      trader.is_infinite_ammo
    )),
    Some(("stalker_novice", Some("sim_novice"), true)),
    "a stalker reloads from nothing"
  );
  // The character dresses it over its section's visual.
  assert_eq!(
    objects.get_visuals().get(stalker).map(|visual| &*visual.name),
    Some("actors\\novice")
  );
  assert_eq!(held(objects, stalker), ["device_pda", "medkit", "medkit"]);

  // What it holds comes online with it, as the spawn command brings it online once made.
  let switched: Vec<ObjectId> = game.world.objects.bring_online(stalker, 0);

  assert_eq!(switched.len(), 4);
  assert!(
    game
      .world
      .objects
      .get_children(stalker)
      .iter()
      .all(|item| game.world.objects.is_online(*item))
  );
}

#[test]
fn makes_a_monster_alive_in_its_visual_and_nothing_more() {
  let mut game: GameState = game();
  let dog: ObjectId = create(&mut game.world.objects, ("dog_weak", ClsId::SmDogS));
  let creature: SimulationCreature = SimulationCreature {
    visual: ObjectVisual::of_name("monsters\\dog\\dog_weak"),
    profile: String::from("default"),
  };

  assert_eq!(game.make_creature(dog, &creature), Vec::<String>::new());

  let objects: &ObjectRegistry = &game.world.objects;

  assert_eq!(
    objects.get_creatures().get(dog).map(|creature| creature.health),
    Some(1.0)
  );
  assert_eq!(
    objects.get_visuals().get(dog).map(|visual| &*visual.name),
    Some("monsters\\dog\\dog_weak")
  );
  assert!(objects.get_traders().get(dog).is_none());
  assert!(held(objects, dog).is_empty());
}

#[test]
fn makes_a_stalker_whose_profile_no_list_declares_with_its_supplies_and_an_issue() {
  let mut game: GameState = game();
  let stalker: ObjectId = create(&mut game.world.objects, ("sim_stalker_lost", ClsId::AiStlS));
  let creature: SimulationCreature = SimulationCreature {
    visual: ObjectVisual::of_name("actors\\stalker_neutral"),
    profile: String::from("stalker_lost"),
  };
  let issues: Vec<String> = game.make_creature(stalker, &creature);

  // No character to pick, so none of a character's supplies, but the PDA every stalker is made with.
  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(issues[0].contains("stalker_lost"), "{issues:?}");
  assert_eq!(held(&game.world.objects, stalker), ["device_pda"]);
}
