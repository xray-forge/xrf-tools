use std::sync::Arc;
use std::time::Duration;

use xrf_game_contract::{CreatureRequests, SoundCue, SoundKind, SoundReference, WeaponCommand};
use xrf_game_effects::{EffectEvent, EffectEventKind, EffectSource};
use xrf_game_inventory::{InventoryCommand, InventoryRefusal};
use xrf_game_loop::{LoopOutcome, LoopState};
use xrf_game_objects::{EntityName, ObjectCreature, ObjectId};
use xrf_game_script::{
  BinderUpdate, GameAction, GameObjectApi, ScriptFunction, ScriptModule, ScriptValue, SetHealthAction,
};
use xrf_game_vitals::StaminaConfig;

use crate::fixtures::combat_fixtures::{STALKER_DEFINITIONS, set_health};
use crate::fixtures::definition_fixtures::read_definitions;
use crate::fixtures::fixture_states::{
  control_command, edit_inventory, player_control, player_id, state, static_data_mut,
};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_control_command::GameControlCommand;
use crate::state::game_error::GameError;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;

const MEDKIT: &str = "medkit";

const DEFINITIONS: &str = "\
[entity.medkit]
item = medkit

[item.medkit]
type = consumable
weight = 0.1
cost = 10

[item.medkit.usage]
sound = inv_medkit
effects = medkit, medkit_carry

[effect.medkit]
changes.1.attribute = health
changes.1.amount = 0.3
changes.2.attribute = power
changes.2.amount = 0.2

[effect.medkit_carry]
duration = 10
modifiers.1.attribute = carry_weight
modifiers.1.magnitude = 5
";

/// The player is at half health and half stamina; the medkit's one use gives 0.3 health and 0.2 stamina, and carry
/// weight for ten seconds.
fn holding_a_medkit() -> (GameState, ObjectId) {
  let mut game: GameState = state();
  let definitions: GameDefinitions = read_definitions(&format!("{STALKER_DEFINITIONS}{DEFINITIONS}"));

  let configs: &mut GameStaticData = static_data_mut(&mut game);

  set_health(configs, &definitions);
  configs.items = definitions.items;
  configs.effects = definitions.effects;
  game
    .world
    .objects
    .set_creature(player_id(), ObjectCreature { health: 0.5 });
  game.world.objects.bring_online(player_id(), 0);

  let config: StaminaConfig = game.static_data.stamina;

  game
    .world
    .stores
    .stamina
    .get_mut(player_id(), 0)
    .expect("the player's stamina")
    .set_value(0.5, &config);

  let (mut inventory, objects) = edit_inventory(&mut game);
  let held: ObjectId = inventory
    .give(objects, player_id(), &EntityName::new(MEDKIT))
    .expect("given");

  (game, held)
}

fn use_command(item: ObjectId) -> GameCommand {
  player_control(GameControl::Inventory(InventoryCommand::Use { item: item.get_raw() }))
}

#[test]
fn the_player_uses_a_medkit_at_the_next_tick_healing_and_resting_and_spending_it() {
  let (mut stepper, medkit): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(holding_a_medkit);
  let events: Vec<GameEvent> = stepper.step([use_command(medkit)]);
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
      reference: SoundReference::Definition(String::from("inv_medkit")),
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

/// The binder kills the player on the tick after the use, past the systems that report a death.
#[test]
fn death_of_any_cause_ends_in_its_tick_what_a_used_item_put_on() {
  let (mut stepper, medkit): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let (mut game, medkit) = holding_a_medkit();
    let mut module: ScriptModule = ScriptModule::default();

    module.set_function(
      "dying_binder",
      ScriptFunction::Binder(Arc::new(|api: &mut GameObjectApi<'_>, object: ObjectId, _: Duration| {
        if api.get_value(object, "is_doomed").is_some() {
          SetHealthAction { health: 0.0 }.run(api, object).expect("a creature");
        }

        api.set_value(object, "is_doomed", ScriptValue::Bool(true));
      }) as Arc<BinderUpdate>),
    );
    game.hooks = ResolvedHooks::resolve(&module).expect("the script's hooks");
    assert!(game.open_scripts(0).bind(player_id(), "dying_binder"));

    (game, medkit)
  });
  let list_told = |events: Vec<GameEvent>| -> Vec<(EffectEventKind, EffectSource)> {
    events
      .into_iter()
      .filter_map(|event| match event {
        GameEvent::Effect(EffectEvent { kind, source, .. }) => Some((kind, source)),
        _ => None,
      })
      .collect()
  };
  let source: EffectSource = EffectSource::Item {
    item: medkit,
    entity: EntityName::new(MEDKIT),
  };

  assert_eq!(
    list_told(stepper.step([use_command(medkit)])),
    [
      (EffectEventKind::Applied, source.clone()),
      (EffectEventKind::Applied, source.clone())
    ]
  );
  assert!(stepper.get_state().world.stores.effects.contains(player_id()));
  assert_eq!(list_told(stepper.step([])), [(EffectEventKind::Removed, source)]);
  assert!(!stepper.get_state().world.objects.is_alive(player_id()));
  assert!(stepper.get_state().world.stores.effects.is_empty());
}

#[test]
fn a_use_is_refused_at_once_for_a_dead_or_offline_owner_and_dropped_for_an_item_gone_by_its_tick() {
  let (mut dead, medkit) = holding_a_medkit();

  dead
    .world
    .objects
    .set_creature(player_id(), ObjectCreature { health: 0.0 });

  assert_eq!(
    dead.apply(use_command(medkit)),
    LoopOutcome::Refused(GameError::Inventory(InventoryRefusal::CannotUse))
  );

  let (mut offline, medkit) = holding_a_medkit();

  offline.world.objects.take_offline(player_id());

  assert_eq!(
    offline.apply(use_command(medkit)),
    LoopOutcome::Refused(GameError::Inventory(InventoryRefusal::CannotUse))
  );

  // Released after it was queued, so the tick's second check makes nothing.
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
    let (mut game, medkit) = holding_a_medkit();

    assert_eq!(game.apply(use_command(medkit)), LoopOutcome::Taken);
    game.world.objects.release(medkit);

    game
  });
  let events: Vec<GameEvent> = stepper.step([]);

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
  let (mut stepper, (stalker, medkit)): (SyncTestStepper, (ObjectId, ObjectId)) = SyncTestStepper::new_with(|| {
    let (mut game, _) = holding_a_medkit();
    let stalker: ObjectId = ObjectId::of_index(0);

    game.world.objects.set_creature(stalker, ObjectCreature { health: 0.5 });
    game.world.objects.bring_online(stalker, 0);

    let (mut inventory, objects) = edit_inventory(&mut game);
    let medkit: ObjectId = inventory
      .give(objects, stalker, &EntityName::new(MEDKIT))
      .expect("given");

    assert!(
      game.world.stores.intents.get(stalker).is_none(),
      "no controller drives it"
    );

    (game, (stalker, medkit))
  });
  let events: Vec<GameEvent> = stepper.step([control_command(GameControlCommand {
    creature: stalker.get_raw(),
    control: GameControl::Inventory(InventoryCommand::Use { item: medkit.get_raw() }),
  })]);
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

/// The requests wait in the saved state.
#[test]
fn requests_a_script_makes_after_their_systems_stepped_are_made_next_tick() {
  let ask = |medkit: ObjectId| CreatureRequests {
    use_presses: 1,
    weapon: vec![WeaponCommand::Reload],
    equip: Some(medkit),
    items: vec![medkit],
    ..CreatureRequests::default()
  };
  let (mut stepper, medkit): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let (mut game, medkit) = holding_a_medkit();
    let mut module: ScriptModule = ScriptModule::default();

    module.set_function(
      "asking_binder",
      ScriptFunction::Binder(
        Arc::new(move |api: &mut GameObjectApi<'_>, object: ObjectId, _: Duration| {
          if api.get_value(object, "asked").is_none() {
            api.set_value(object, "asked", ScriptValue::Bool(true));
            api
              .request(object, |requests| *requests = ask(medkit))
              .expect("a creature");
          }
        }) as Arc<BinderUpdate>,
      ),
    );
    game.hooks = ResolvedHooks::resolve(&module).expect("the script's hooks");
    assert!(game.open_scripts(0).bind(player_id(), "asking_binder"));

    (game, medkit)
  });
  let is_used = |events: &[GameEvent]| {
    events
      .iter()
      .any(|event| matches!(event, GameEvent::Use(used) if used.item == medkit))
  };

  assert!(!is_used(&stepper.step([])), "its system stepped before");
  assert_eq!(
    stepper.get_state().world.stores.requests.get(player_id()),
    Some(&ask(medkit))
  );
  assert!(is_used(&stepper.step([])));
  assert!(stepper.get_state().world.stores.requests.is_empty());
}

#[test]
fn a_quick_slot_uses_the_medkit_it_names_at_the_next_tick_and_is_refused_once_none_is_left() {
  let (mut stepper, medkit): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(holding_a_medkit);
  let use_quick = || player_control(GameControl::Inventory(InventoryCommand::UseQuick { slot: 1 }));

  stepper.step([player_control(GameControl::Inventory(InventoryCommand::SetQuick {
    slot: 1,
    entity: Some(EntityName::new(MEDKIT)),
  }))]);

  let events: Vec<GameEvent> = stepper.step([use_quick()]);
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
  assert_eq!(
    stepper.step_refused(use_quick()),
    GameError::Inventory(InventoryRefusal::NoneCarried)
  );
}
