use std::sync::Arc;
use std::time::Duration;

use xrf_game_archive::StateReadNote;
use xrf_game_attributes::AttributeId;
use xrf_game_config::ConfigFile;
use xrf_game_contract::{CreatureRequests, SoundCue, SoundKind, WeaponCommand};
use xrf_game_effects::{AttributeChange, EffectDefinition, EffectDuration, EffectRefusal, EffectStacking, StackPolicy};
use xrf_game_health::HealthConfigs;
use xrf_game_inventory::{InventoryCommand, InventoryRefusal, ItemConfig, ItemConfigs, ItemUsage};
use xrf_game_loop::{LoopOutcome, LoopState, LoopStepper};
use xrf_game_objects::{ObjectCreature, ObjectId};
use xrf_game_script::ScriptValue;
use xrf_game_vitals::StaminaConfig;
use xrf_spawn::ClsId;

use crate::fixtures::fixture_states::{STEP, edit_inventory, player_control, player_id, state, static_data_mut};
use crate::script::game_object_api::GameObjectApi;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::script::script_callbacks::BinderUpdate;
use crate::script::script_function::ScriptFunction;
use crate::script::script_module::ScriptModule;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_control_command::GameControlCommand;
use crate::state::game_error::GameError;
use crate::state::game_event::GameEvent;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;

/// The medkit's section.
const MEDKIT: &str = "medkit";

const SYSTEM: &str = "\
[creature_immunities]
fire_wound_immunity = 1

[stalker_condition]
health_hit_part = 1

[stalker]
class = AI_STL_S
immunities_sect = creature_immunities
condition_sect = stalker_condition
";

/// The fixture's game whose player, at half health and half stamina, holds a medkit of one use giving 0.3 health and
/// 0.2 stamina.
fn holding_a_medkit() -> (GameState, ObjectId) {
  let system: ConfigFile = ConfigFile::parse("system.ltx", SYSTEM).expect("parsed");
  let mut game: GameState = state();
  let medkit: ItemConfig = ItemConfig {
    usage: Some(ItemUsage {
      uses: 1,
      is_removed_when_spent: true,
      sound: Some(String::from("interface\\inv_medkit")),
    }),
    ..ItemConfig::default()
  };
  let change = |attribute: AttributeId, amount: f32| AttributeChange { attribute, amount };

  let configs: &mut GameStaticData = static_data_mut(&mut game);

  configs.health = HealthConfigs::read(&system);
  configs.items = Arc::new(ItemConfigs::new([(String::from(MEDKIT), ClsId::SFood, medkit)]));
  let refused: Vec<EffectRefusal> = configs.effects.add_item(
    MEDKIT,
    vec![EffectDefinition {
      key: String::from(MEDKIT),
      duration: EffectDuration::Instant,
      changes: vec![change(AttributeId::HEALTH, 0.3), change(AttributeId::POWER, 0.2)],
      modifiers: Vec::new(),
      stacking: EffectStacking {
        group: String::from(MEDKIT),
        policy: StackPolicy::Replace,
      },
    }],
    &configs.attributes,
  );

  assert!(refused.is_empty(), "{refused:?}");
  game
    .world
    .objects
    .set_creature(player_id(), ObjectCreature { health: 0.5 });

  let config: StaminaConfig = game.static_data.stamina;

  game
    .world
    .stores
    .stamina
    .get_mut(player_id(), 0)
    .expect("the player's stamina")
    .set_value(0.5, &config);

  let (mut inventory, objects) = edit_inventory(&mut game);
  let held: ObjectId = inventory.give(objects, player_id(), MEDKIT).expect("given");

  (game, held)
}

fn use_command(item: ObjectId) -> GameCommand {
  player_control(GameControl::Inventory(InventoryCommand::Use { item: item.get_raw() }))
}

#[test]
fn the_player_uses_a_medkit_at_the_next_tick_healing_and_resting_and_spending_it() {
  let (game, medkit) = holding_a_medkit();
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, game);
  let events: Vec<GameEvent> = stepper.step([use_command(medkit)]).expect("a step");
  let game: &GameState = stepper.get_state();
  let health: f32 = game
    .world
    .objects
    .get_creatures()
    .get(player_id())
    .expect("a creature")
    .health;
  let power: f32 = game.world.stores.stamina.get(player_id()).expect("stamina").get_value();

  assert!((health - 0.8).abs() < 1e-4, "health {health}");
  assert!(
    (power - 0.7).abs() < 1e-2,
    "stamina {power}, which the tick's rest raises a little more"
  );
  assert!(
    game.world.objects.get_records().get(medkit).is_none(),
    "a spent medkit is released"
  );
  assert!(events.iter().any(|event| matches!(
    event,
    GameEvent::Use(used) if used.item == medkit && used.is_spent
  )));
  assert!(
    events.contains(&GameEvent::Sound(SoundCue {
      kind: SoundKind::ItemUse,
      reference: String::from("interface\\inv_medkit"),
      object: player_id(),
      position: game
        .world
        .objects
        .get_records()
        .get(player_id())
        .expect("the player")
        .position,
      volume: 1.0,
    }))
  );
}

#[test]
fn a_use_is_refused_at_once_for_a_dead_owner_and_dropped_for_an_item_gone_by_its_tick() {
  let (mut dead, medkit) = holding_a_medkit();

  dead
    .world
    .objects
    .set_creature(player_id(), ObjectCreature { health: 0.0 });

  assert_eq!(
    dead.apply(use_command(medkit)),
    LoopOutcome::Refused(GameError::Inventory(InventoryRefusal::CannotUse))
  );

  // Queued, then released before its tick: the tick checks again and makes nothing.
  let (mut game, medkit) = holding_a_medkit();

  assert_eq!(game.apply(use_command(medkit)), LoopOutcome::Taken);
  game.world.objects.release(medkit);

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, game);
  let events: Vec<GameEvent> = stepper.step([]).expect("a step");

  assert!(!events.iter().any(|event| matches!(event, GameEvent::Use(_))));
  assert!(
    (stepper
      .get_state()
      .world
      .objects
      .get_creatures()
      .get(player_id())
      .expect("a creature")
      .health
      - 0.5)
      .abs()
      < 1e-4
  );
}

#[test]
fn a_stalker_no_controller_drives_uses_an_item_too() {
  let (mut game, _) = holding_a_medkit();
  let stalker: ObjectId = ObjectId::of_index(0);

  game.world.objects.set_creature(stalker, ObjectCreature { health: 0.5 });

  let (mut inventory, objects) = edit_inventory(&mut game);
  let medkit: ObjectId = inventory.give(objects, stalker, MEDKIT).expect("given");

  assert!(
    game.world.stores.intents.get(stalker).is_none(),
    "no controller drives it"
  );

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, game);
  let events: Vec<GameEvent> = stepper
    .step([GameCommand::Control(GameControlCommand {
      creature: stalker.get_raw(),
      control: GameControl::Inventory(InventoryCommand::Use { item: medkit.get_raw() }),
    })])
    .expect("a step");
  let health: f32 = stepper
    .get_state()
    .world
    .objects
    .get_creatures()
    .get(stalker)
    .expect("a creature")
    .health;

  assert!((health - 0.8).abs() < 1e-4, "health {health}");
  assert!(
    events
      .iter()
      .any(|event| matches!(event, GameEvent::Use(used) if used.owner == stalker))
  );
  assert!(
    !stepper.get_state().world.stores.intents.contains(stalker),
    "a use makes it no controller"
  );
  assert!(stepper.get_state().world.stores.requests.is_empty());
}

/// A script asks after every system taking requests has stepped, so what it asks waits in the saved state: a game
/// loaded from that save makes it at its next tick, as the game played on did.
#[test]
fn requests_a_script_makes_after_their_systems_stepped_are_made_next_tick_through_a_save() {
  let (mut game, medkit) = holding_a_medkit();
  let asked: CreatureRequests = CreatureRequests {
    use_presses: 1,
    weapon: vec![WeaponCommand::Reload],
    items: vec![medkit],
    ..CreatureRequests::default()
  };
  let asking: CreatureRequests = asked.clone();
  let mut module: ScriptModule = ScriptModule::default();

  module.set_function(
    "asking_binder",
    ScriptFunction::Binder(
      Arc::new(move |api: &mut GameObjectApi<'_>, object: ObjectId, _: Duration| {
        if api.get_value(object, "asked").is_none() {
          let tick: u64 = api.get_tick();

          api.set_value(object, "asked", ScriptValue::Bool(true));
          *api.world.stores.requests.get_mut_or_default(object, tick) = asking.clone();
        }
      }) as Arc<BinderUpdate>,
    ),
  );
  game.hooks = ResolvedHooks::resolve(&module).expect("the script's hooks");
  game.world.objects.bring_online(player_id(), 0);
  assert!(game.open_scripts(0).bind(player_id(), "asking_binder"));

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, game);
  let is_used = |events: &[GameEvent]| {
    events
      .iter()
      .any(|event| matches!(event, GameEvent::Use(used) if used.item == medkit))
  };

  assert!(
    !is_used(&stepper.step([]).expect("a step")),
    "its system stepped before"
  );

  let tick: u64 = stepper.get_time().tick;
  let state: &GameState = stepper.get_state();
  let body: Vec<u8> = state
    .take_saved()
    .encode(&state.static_data.get_state_keys())
    .expect("a save");

  assert_eq!(state.world.stores.requests.get(player_id()), Some(&asked));
  assert!(is_used(&stepper.step([]).expect("a step")));
  assert!(stepper.get_state().world.stores.requests.is_empty());

  let played_on: GameStateDigest = GameStateDigest::of(stepper.get_time().tick, stepper.get_state());

  stepper
    .restore(tick, |state: &mut GameState| {
      let (saved, notes): (GameSaved, Vec<StateReadNote>) = state.read_saved(&body)?;

      assert!(notes.is_empty(), "{notes:?}");

      state.load_saved(saved)
    })
    .expect("loaded");

  assert_eq!(stepper.get_state().world.stores.requests.get(player_id()), Some(&asked));
  assert!(is_used(&stepper.step([]).expect("a step")));
  assert!(stepper.get_state().world.stores.requests.is_empty());
  assert_eq!(
    GameStateDigest::of(stepper.get_time().tick, stepper.get_state()),
    played_on
  );
}

#[test]
fn a_quick_slot_uses_the_medkit_it_names_at_the_next_tick_then_nothing_once_none_is_left() {
  let (mut game, medkit) = holding_a_medkit();
  // The fixture's player is offline, so its medkit stands nowhere until placed as coming online places it: a quick
  // slot finds only what is on the belt or in the ruck.
  let (mut inventory, objects) = edit_inventory(&mut game);

  assert_eq!(inventory.place_held(objects, player_id()), 1);
  let use_quick = || player_control(GameControl::Inventory(InventoryCommand::UseQuick { slot: 1 }));

  assert_eq!(
    game.apply(player_control(GameControl::Inventory(InventoryCommand::SetQuick {
      slot: 1,
      section: Some(String::from(MEDKIT)),
    }))),
    LoopOutcome::Taken
  );

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, game);
  let events: Vec<GameEvent> = stepper.step([use_quick()]).expect("a step");
  let health: f32 = stepper
    .get_state()
    .world
    .objects
    .get_creatures()
    .get(player_id())
    .expect("a creature")
    .health;

  assert!((health - 0.8).abs() < 1e-4, "health {health}");
  assert!(events.iter().any(|event| matches!(
    event,
    GameEvent::Use(used) if used.item == medkit && used.is_spent
  )));
  assert!(
    !stepper
      .step([use_quick()])
      .expect("a step")
      .iter()
      .any(|event| matches!(event, GameEvent::Use(_))),
    "none is left, so the slot naming the medkit uses nothing"
  );
}
