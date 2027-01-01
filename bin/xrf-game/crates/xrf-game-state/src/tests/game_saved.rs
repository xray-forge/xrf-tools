//! Saves of a running game load back in place between ticks.

use std::sync::Arc;
use std::time::Duration;

use xrf_game_attributes::{
  AttributeAggregate, AttributeId, AttributeModifier, AttributeRegistry, AttributeValues, CreatureAttributes,
  ModifierOperation,
};
use xrf_game_contract::{DamageTypeId, ItemType, MovementAction, MovementInputKind};
use xrf_game_graph::{GraphVertex, LevelId, WorldGraphBuilder};
use xrf_game_health::CreatureWounds;
use xrf_game_inventory::{InventoryMut, ItemDefinitions, ItemPlace, SlotDefinitions};
use xrf_game_loop::{LoopState, LoopStepper, LoopTime};
use xrf_game_movement::{MovementInput, WalkStance};
use xrf_game_objects::{EntityName, ObjectId, ObjectRecord, ObjectRegistry};
use xrf_game_serialization::{StateEncoder, StateKeyChanges, StateKeys, StateReadNote, StateSerialize, StateWriter};
use xrf_math::glam::Vec3;

use crate::difficulty::difficulty_command::DifficultyCommand;
use crate::fixtures::combat_fixtures::{STALKER_DEFINITIONS, add_shooter, arm, armed_state, attack, set_health};
use crate::fixtures::definition_fixtures::{DAMAGE_TYPES, read_definitions};
use crate::fixtures::difficulty_fixtures::{DIFFICULTIES, choose_presets, with_difficulties};
use crate::fixtures::fixture_states::{
  LEVEL, NEXT_LEVEL, PRIMARY_SLOT, STEP, create_item, edit_inventory, next_level, patrol_state, player_control,
  player_id, record, squad_state, state, static_data_mut, travel_state, walking_state, world_command,
};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::digest::game_state_digests::GameStateDigests;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_rules::GameRules;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

fn hold(action: MovementAction, is_pressed: bool) -> GameCommand {
  player_control(GameControl::Input(MovementInput {
    at: Duration::ZERO,
    kind: MovementInputKind::Action { action, is_pressed },
  }))
}

fn run(stepper: &mut LoopStepper<GameState>, ticks: usize) {
  for _ in 0..ticks {
    stepper.step([]).expect("a step");
  }
}

#[test]
fn writes_the_parts_it_copies_as_the_state_writes_them() {
  for game in [squad_state(), patrol_state(), walking_state()] {
    let keys: StateKeys<'_> = game.static_data.get_state_keys();
    let mut encoder: StateEncoder<'_> = StateEncoder::new(&keys);

    game.write_saved(&mut encoder);

    let saved: GameSaved = game.take_saved();

    assert_eq!(saved.encode(&keys).expect("a save"), encoder.finish().expect("a save"));
    assert_eq!(GameStateDigest::of_saved(7, &saved), GameStateDigest::of(7, &game));
  }
}

/// Saved crouching on the move; after the load, the game reaches the same state as before it, bit for bit.
#[test]
fn loads_a_save_in_place_back_to_the_digest_it_was_saved_at() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), walking_state());

  stepper
    .step([hold(MovementAction::Forward, true), hold(MovementAction::Down, true)])
    .expect("a step");
  run(&mut stepper, 30);

  let tick: u64 = stepper.get_time().tick;
  let digest: GameStateDigest = GameStateDigest::of(tick, stepper.get_state());
  let body: Vec<u8> = {
    let state: &GameState = stepper.get_state();

    state
      .take_saved()
      .encode(&state.static_data.get_state_keys())
      .expect("a save")
  };

  stepper.step([hold(MovementAction::Down, false)]).expect("a step");
  run(&mut stepper, 40);

  let walked_on: GameStateDigest = GameStateDigest::of(stepper.get_time().tick, stepper.get_state());

  assert_ne!(
    GameStateDigest::of(tick, stepper.get_state()),
    digest,
    "the walk moved on"
  );

  stepper
    .restore(tick, |state: &mut GameState| {
      let (saved, notes): (GameSaved, Vec<StateReadNote>) = state.read_saved(&body)?;

      assert!(notes.is_empty(), "{notes:?}");

      state.load_saved(saved)
    })
    .expect("loaded");

  let state: &GameState = stepper.get_state();
  let walk = state.get_player_body().expect("the player's body").get_walk();
  let character = walk.character.get().expect("a controller made again");

  assert_eq!(stepper.get_time().tick, tick);
  assert_eq!(GameStateDigest::of(tick, state), digest);
  assert_eq!(walk.stance, WalkStance::Crouching);
  assert!(state.level.physics.get_character(character).is_ok());

  stepper.step([hold(MovementAction::Down, false)]).expect("a step");
  run(&mut stepper, 40);

  assert_eq!(
    GameStateDigest::of(stepper.get_time().tick, stepper.get_state()),
    walked_on
  );
}

/// Creates a game of the fixtures' difficulties.
fn difficult_state() -> GameState {
  with_difficulties(squad_state(), DIFFICULTIES)
}

fn save(game: &GameState) -> Vec<u8> {
  game
    .take_saved()
    .encode(&game.static_data.get_state_keys())
    .expect("a save")
}

/// Loads `body` into `game` as a load does, and returns the lines of what no longer fits.
fn load(game: &mut GameState, body: &[u8]) -> Result<Vec<String>, String> {
  let (mut saved, notes): (GameSaved, Vec<StateReadNote>) = game.read_saved(body).expect("a body");

  assert!(notes.is_empty(), "{notes:?}");

  let lines: Vec<String> = saved.reconcile(&game.static_data, &StateKeyChanges::default());

  game
    .load_saved(saved)
    .map(|()| lines)
    .map_err(|error| error.to_string())
}

#[test]
fn keeps_through_a_save_the_preset_and_the_value_that_world_commands_set_moving_only_their_field() {
  let base: GameStateDigests = GameStateDigests::of(0, &difficult_state());
  let mut game: GameState = difficult_state();

  for command in [
    DifficultyCommand::SetPreset {
      difficulty: String::from("gameplay"),
      preset: String::from("master"),
    },
    DifficultyCommand::SetValue {
      difficulty: String::from("my_mod.survival"),
      path: String::from("damage_dealt"),
      value: String::from("0.65"),
    },
  ] {
    assert!(matches!(
      game.apply(world_command(GameWorldCommand::ChangeDifficulty(command))),
      Ok(())
    ));
  }

  assert_eq!(game.difficulty.damage_dealt, 0.65);

  let moved: GameStateDigests = GameStateDigests::of(0, &game);

  assert_ne!(moved.whole, base.whole);
  assert_eq!(moved.fields.find_differences(&base.fields), ["rules.difficulties"]);

  let mut loading: GameState = difficult_state();

  assert_eq!(load(&mut loading, &save(&game)), Ok(Vec::new()));
  assert_eq!(loading.rules, game.rules);
  assert_eq!(loading.difficulty, game.difficulty);
  assert_eq!(GameStateDigests::of(0, &loading).whole, moved.whole);
}

#[test]
fn refuses_a_change_of_difficulty_that_does_not_read_and_keeps_what_was_played() {
  let mut game: GameState = difficult_state();
  let rules: GameRules = game.rules.clone();
  let Err(refusal) = game.apply(world_command(GameWorldCommand::ChangeDifficulty(
    DifficultyCommand::SetValue {
      difficulty: String::from("my_mod.survival"),
      path: String::from("damage_dealt"),
      value: String::from("much"),
    },
  ))) else {
    panic!("the value is taken");
  };

  assert!(
    refusal.to_string().starts_with("difficulty value 'damage_dealt'"),
    "{refusal}"
  );
  assert_eq!(game.rules, rules);
  assert_eq!(game.difficulty.damage_dealt, 1.0);
}

#[test]
fn loads_a_save_into_changed_difficulties_with_their_new_values_or_refuses_it_naming_what_is_gone() {
  let mut game: GameState = difficult_state();

  game
    .change_difficulty(DifficultyCommand::SetPreset {
      difficulty: String::from("my_mod.survival"),
      preset: String::from("hard"),
    })
    .expect("a preset");

  let body: Vec<u8> = save(&game);
  let mut rebalanced: GameState = with_difficulties(
    squad_state(),
    &DIFFICULTIES.replace("presets.hard.damage_dealt = 0.8", "presets.hard.damage_dealt = 0.7"),
  );

  assert_eq!(load(&mut rebalanced, &body), Ok(Vec::new()));
  assert_eq!(rebalanced.difficulty.damage_dealt, 0.7);

  for (from, to, refusal) in [
    (
      "presets.hard",
      "presets.harsh",
      "difficulty 'my_mod.survival' has no preset 'hard'",
    ),
    (
      "difficulty.my_mod.survival",
      "difficulty.endurance",
      "no definition declares a difficulty 'my_mod.survival'",
    ),
  ] {
    let mut other: GameState = with_difficulties(squad_state(), &DIFFICULTIES.replace(from, to));
    let digest: GameStateDigest = GameStateDigest::of(0, &other);
    let error: String = load(&mut other, &body).expect_err("refused");

    assert!(error.contains(refusal), "{error}");
    assert_eq!(GameStateDigest::of(0, &other), digest, "nothing changes");
  }
}

#[test]
fn refuses_a_save_whose_value_set_by_hand_no_longer_reads_or_belongs_to_another_difficulty() {
  let mut game: GameState = difficult_state();

  game
    .change_difficulty(DifficultyCommand::SetValue {
      difficulty: String::from("gameplay"),
      path: String::from("death_loot"),
      value: String::from("master"),
    })
    .expect("a value");

  let body: Vec<u8> = save(&game);

  for (definitions, refusal) in [
    (
      DIFFICULTIES
        .replace("[loot_counts.master]\n", "")
        .replace("death_loot = master", "death_loot = default"),
      "difficulty value 'death_loot': nothing declares [loot_counts.master]",
    ),
    (
      String::from(
        "[loot_counts.default]\n[loot_counts.master]\n[difficulty.gameplay]\ndefault = stalker\n\
         presets.stalker.damage_dealt = 1\n[difficulty.my_mod.survival]\ndefault = normal\n\
         presets.normal.death_loot = default\n",
      ),
      "difficulty 'gameplay' cannot set 'death_loot', which is a value of 'my_mod.survival'",
    ),
  ] {
    let mut other: GameState = with_difficulties(squad_state(), &definitions);
    let digest: GameStateDigest = GameStateDigest::of(0, &other);
    let error: String = load(&mut other, &body).expect_err("refused");

    assert!(error.contains(refusal), "{error}");
    assert_eq!(GameStateDigest::of(0, &other), digest, "nothing changes");
  }
}

#[test]
fn starts_a_difficulty_that_a_save_lacks_at_its_default_with_a_note() {
  let body: Vec<u8> = save(&with_difficulties(
    squad_state(),
    "[difficulty.my_mod.survival]\ndefault = hard\npresets.hard.damage_dealt = 0.8\n",
  ));
  let mut game: GameState = difficult_state();

  assert_eq!(
    load(&mut game, &body),
    Ok(vec![String::from(
      "the save lacks the difficulty 'gameplay', which starts at its default preset"
    )])
  );
  assert_eq!(
    game.rules,
    choose_presets(&[("gameplay", "stalker"), ("my_mod.survival", "hard")])
  );
  assert_eq!(game.difficulty.damage_dealt, 0.8);
}

/// Such a save was written before the game kept its rules.
#[test]
fn reads_a_save_without_rules_as_one_of_no_difficulty_noting_the_default() {
  let mut game: GameState = difficult_state();

  let keys: StateKeys<'_> = game.static_data.get_state_keys();
  let mut encoder: StateEncoder<'_> = StateEncoder::new(&keys);

  encoder.begin_struct();
  encoder.write_field("world");
  game.world.write(&mut encoder);
  encoder.write_field("progress");
  game.progress.write(&mut encoder);
  encoder.write_field("level");
  encoder.begin_struct();
  encoder.write_field("graph_level");
  game.level.graph_level.write(&mut encoder);
  encoder.write_field("entered");
  game.level.entered.write(&mut encoder);
  encoder.end_struct();
  encoder.end_struct();

  let body: Vec<u8> = encoder.finish().expect("a save");
  let (saved, notes): (GameSaved, Vec<StateReadNote>) = game.read_saved(&body).expect("a body");

  assert_eq!(saved.rules, GameRules::default());
  assert_eq!(
    notes,
    [StateReadNote::Defaulted {
      owner: "GameSaved",
      field: String::from("rules")
    }]
  );
}

/// The levels come in another order and the vertices with them, as after an edit of the world.
#[test]
fn reads_a_save_by_the_names_of_its_levels_into_a_graph_that_numbers_them_otherwise() {
  let game: GameState = travel_state();
  let body: Vec<u8> = game
    .take_saved()
    .encode(&game.static_data.get_state_keys())
    .expect("a save");
  let mut builder: WorldGraphBuilder = WorldGraphBuilder::default();

  for (name, x) in [("hilltop", 1000.0), ("shore", 0.0)] {
    let level: LevelId = builder.add_level(name);

    builder.add_vertex(GraphVertex {
      level,
      level_point: Vec3::ZERO,
      game_point: Vec3::new(x, 0.0, 0.0),
      kind: [0; 4],
    });
  }

  let mut other: GameState = state();

  static_data_mut(&mut other).graph = Arc::new(builder.build().expect("a graph"));

  let (saved, notes): (GameSaved, Vec<StateReadNote>) = other.read_saved(&body).expect("a body");
  let shore: LevelId = LevelId::new(1, "shore");

  assert!(notes.is_empty(), "{notes:?}");
  assert_eq!(saved.level.graph_level, Some(shore));
  assert_eq!(saved.world.objects.get_level(player_id()), Some(shore));
  assert_eq!(
    saved.world.objects.count_on_level(shore),
    game.world.objects.count_on_level(*LEVEL)
  );
}

#[test]
fn releases_a_loaded_object_of_the_level_when_the_level_is_left() {
  let mut game: GameState = travel_state();
  let stairs: ObjectId = game
    .world
    .objects
    .create(
      ObjectRecord {
        is_level_scoped: true,
        ..record(String::from("stairs"), "stairs", Vec3::ZERO)
      },
      Some(*LEVEL),
    )
    .expect("created");
  let body: Vec<u8> = game
    .take_saved()
    .encode(&game.static_data.get_state_keys())
    .expect("a save");
  let (saved, notes): (GameSaved, Vec<StateReadNote>) = game.read_saved(&body).expect("a body");

  assert!(notes.is_empty(), "{notes:?}");

  game.load_saved(saved).expect("loaded");
  assert!(game.world.objects.get_records().get(stairs).is_some());

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), game);

  stepper
    .step([world_command(GameWorldCommand::ReplaceLevel(Box::new(next_level(
      Some(*NEXT_LEVEL),
      None,
    ))))])
    .expect("a step");

  assert!(stepper.get_state().world.objects.get_records().get(stairs).is_none());
}

#[test]
fn refuses_in_place_a_save_of_another_level() {
  let mut game: GameState = walking_state();
  let mut saved: GameSaved = game.take_saved();
  let before: GameStateDigest = GameStateDigest::of(0, &game);

  saved.level.graph_level = Some(*NEXT_LEVEL);

  assert!(game.load_saved(saved).is_err());
  assert_eq!(GameStateDigest::of(0, &game), before);
}

/// Creates the armed game with a stalker to shoot, under the damage types `types`.
fn shooting_state(types: &str) -> (GameState, ObjectId) {
  let mut game: GameState = armed_state();

  set_health(
    static_data_mut(&mut game),
    &read_definitions(&format!("{types}{STALKER_DEFINITIONS}")),
  );

  let stalker: ObjectId = add_shooter(&mut game);

  arm(&mut game, (stalker, 30));

  (game, stalker)
}

/// Returns the size that bullets opened of all the player's wounds, or `None` for a player without wounds.
fn get_bullet_wounds(game: &GameState) -> Option<f32> {
  let bullet: DamageTypeId = game.static_data.damage_types.get_names().find("bullet")?;
  let wounds: &CreatureWounds = game.get_health().get_wounds(player_id())?;

  Some(wounds.get_wounds().iter().map(|wound| wound.get_size_of(bullet)).sum())
}

#[test]
fn keeps_wounds_through_a_save_by_the_names_of_their_damage_types() {
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| shooting_state(DAMAGE_TYPES));

  attack(&mut stepper, stalker);

  let game: &GameState = stepper.get_state();
  let body: Vec<u8> = save(game);
  let size: f32 = get_bullet_wounds(game).expect("the player bleeds");

  assert!(size > 0.0);

  // The type has another index here, so only its name finds the wounds.
  let mut reordered: GameState = shooting_state(&DAMAGE_TYPES.replace("order = 70", "order = 1")).0;

  assert_eq!(load(&mut reordered, &body), Ok(Vec::new()));
  assert_eq!(get_bullet_wounds(&reordered), Some(size));

  let mut other: GameState = shooting_state(&DAMAGE_TYPES.replace("damage_type.bullet", "damage_type.slug")).0;
  let (saved, notes): (GameSaved, Vec<StateReadNote>) = other.read_saved(&body).expect("a body");

  assert!(
    notes.iter().any(|note| format!("{note:?}").contains("bullet")),
    "{notes:?}"
  );
  other
    .load_saved(saved)
    .expect("loaded without the wounds of a lost type");
}

/// Returns the factor on the power of hits of `damage_type` that the player's modifiers leave of 1, or `None` for a
/// game without the type.
fn get_immunity(game: &GameState, damage_type: &str) -> Option<f32> {
  let attributes: &AttributeRegistry = &game.static_data.attributes;
  let immunity: AttributeId = attributes.find(&format!("immunity_{damage_type}"))?;

  Some(AttributeValues::new(attributes, game.world.stores.attributes.get(player_id())).get_current(immunity, 1.0))
}

#[test]
fn keeps_the_attributes_of_a_creature_through_a_save_by_their_names() {
  let mut game: GameState = shooting_state(DAMAGE_TYPES).0;
  let attributes: &AttributeRegistry = &game.static_data.attributes;
  let halve = |damage_type: &str| {
    let attribute: AttributeId = attributes
      .find(&format!("immunity_{damage_type}"))
      .expect("an attribute");
    let mut aggregate: AttributeAggregate = AttributeAggregate::new(attribute);

    aggregate.add_modifier(
      &AttributeModifier {
        attribute,
        operation: ModifierOperation::Multiply,
        magnitude: 0.5,
      },
      1,
    );

    aggregate
  };
  let mut row: CreatureAttributes = CreatureAttributes::default();

  row.set_base(AttributeId::SATIETY, 0.25, attributes);
  row.set_aggregates(["bullet", "burn", "cut", "radiation"].map(halve).into());
  game.world.stores.attributes.insert(player_id(), row, 0);

  let body: Vec<u8> = save(&game);
  // Another type before the rest, so a game numbers the attributes of all of them otherwise.
  let mut extended: GameState = shooting_state(&format!(
    "[damage_type.acid]\norder = 1\narmor = none\npush.rule = none\n{DAMAGE_TYPES}"
  ))
  .0;

  assert_ne!(
    extended.static_data.attributes.find("immunity_bullet"),
    game.static_data.attributes.find("immunity_bullet")
  );

  let (saved, notes): (GameSaved, Vec<StateReadNote>) = extended.read_saved(&body).expect("a body");

  // Not reconciled, which would take off modifiers that no effect of the player gives.
  assert!(notes.is_empty(), "{notes:?}");
  extended.load_saved(saved).expect("loaded");

  for damage_type in ["bullet", "burn", "cut", "radiation"] {
    assert_eq!(get_immunity(&extended, damage_type), Some(0.5), "{damage_type}");
  }

  assert_eq!(get_immunity(&extended, "impact"), Some(1.0));
  assert_eq!(
    AttributeValues::new(
      &extended.static_data.attributes,
      extended.world.stores.attributes.get(player_id())
    )
    .get_value(AttributeId::SATIETY),
    0.25
  );
  assert_eq!(GameStateDigest::of(0, &extended), GameStateDigest::of(0, &game));

  let mut other: GameState = shooting_state(&DAMAGE_TYPES.replace("damage_type.bullet", "damage_type.slug")).0;
  let (saved, notes): (GameSaved, Vec<StateReadNote>) = other.read_saved(&body).expect("a body");

  assert!(
    notes.iter().any(|note| format!("{note:?}").contains("immunity_bullet")),
    "{notes:?}"
  );
  other
    .load_saved(saved)
    .expect("loaded without the modifiers of a lost type");
  assert_eq!(get_immunity(&other, "burn"), Some(0.5));
}

#[test]
fn places_again_what_a_save_held_in_a_slot_that_nothing_declares_any_more() {
  const RIFLE: &str = "wpn_test";

  let create = || {
    let mut game: GameState = state();

    static_data_mut(&mut game).items = Arc::new(ItemDefinitions::new(
      [(EntityName::new(RIFLE), create_item(ItemType::Firearm, PRIMARY_SLOT))],
      &AttributeRegistry::default(),
    ));
    game.world.objects.bring_online(player_id(), 0);

    game
  };
  let mut game: GameState = create();
  let (mut inventory, objects): (InventoryMut<'_>, &mut ObjectRegistry) = edit_inventory(&mut game);
  let rifle: ObjectId = inventory
    .give(objects, player_id(), &EntityName::new(RIFLE))
    .expect("given");

  assert_eq!(game.get_inventory().get_place_name(rifle), Some(PRIMARY_SLOT));
  game.progress.time.end_step(&LoopTime { tick: 6, step: STEP });

  let mut other: GameState = create();
  let slots: SlotDefinitions = SlotDefinitions::new(
    game
      .static_data
      .inventory
      .slots
      .iter()
      .filter_map(|(id, slot)| {
        Some((
          String::from(game.static_data.inventory.slots.get_name(id)?),
          slot.clone(),
        ))
      })
      .filter(|(name, _)| name != PRIMARY_SLOT)
      .collect(),
  );

  static_data_mut(&mut other).inventory.slots = Arc::new(slots);

  let (mut saved, notes): (GameSaved, Vec<StateReadNote>) = other.read_saved(&save(&game)).expect("a body");

  assert!(!notes.is_empty(), "the lost slot is noted");
  assert_eq!(
    saved.reconcile(&other.static_data, &StateKeyChanges::default()),
    ["1 held items are placed again, as nothing declares the slots they were in"]
  );
  assert_eq!(
    saved.world.stores.inventory.places.get_changed_tick(rifle),
    Some(6),
    "the next step, of tick 7, changes it again for a model's key"
  );
  other.load_saved(saved).expect("loaded");
  assert_eq!(other.get_inventory().get_place(rifle), Some(ItemPlace::Pack));
  assert_eq!(other.get_inventory().get_active_slot(player_id()), None);
}
