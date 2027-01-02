use std::sync::Arc;

use xrf_error::XrfError;
use xrf_game_console::ConsoleAnswer;
use xrf_game_script::{
  EventDefinitions, HandlerAnswer, HandlerId, HandlerListing, HandlerStage, HandlerStats, ScriptHooks, ScriptModule,
};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::hooked_state;

use crate::fixtures::fixture_server::wait_line;
use crate::read::game_read::GameRead;
use crate::read::handlers::game_handlers_read::GameHandlersRead;
use crate::tests::fixtures::ServerConsole;

#[test]
fn lists_handlers_by_event_with_those_asked_before_it_first_and_their_modules() {
  let mut base: ScriptModule = ScriptModule::new("base");
  let mut addon: ScriptModule = ScriptModule::new("addon");

  base.add_handler("jumped", Arc::new(|_, _| Err(XrfError::invalid("no ground"))));
  base.add_named_handler("on_hit", "hit", Arc::new(|_, _| Ok(())));
  addon.add_object_handler("boss_hit", "hit", Arc::new(|_, _| Ok(())));
  addon.add_named_before_hit_handler("armour", Arc::new(|_, _| Ok(HandlerAnswer::Continue)));
  addon.override_handler("on_hit", Arc::new(|previous| previous));

  let mut state: GameState = hooked_state();

  state.hooks.scripts = ScriptHooks::resolve(&[base, addon], &EventDefinitions::default()).expect("modules that fit");

  let answer: ConsoleAnswer = wait_line(&mut ServerConsole::over(state).ask("handlers"));

  assert_eq!(
    answer.lines,
    [
      "before hit: armour of addon, called 0, refused 0, failed 0",
      "after hit: boss_hit of addon, for 0 subscribed objects, called 0, refused 0, failed 0",
      "after hit: on_hit of base, overridden by addon, called 0, refused 0, failed 0",
      "after jumped in base, called 0, refused 0, failed 0",
    ]
  );
}

#[test]
fn tells_how_often_a_handler_ran_and_why_it_last_failed() {
  let failing: HandlerListing = HandlerListing {
    event: Arc::from("hit"),
    stage: HandlerStage::Before,
    id: HandlerId::Name(Arc::from("armour")),
    modules: vec![Arc::from("addon")],
    subscribers: None,
    stats: HandlerStats {
      called: 7,
      refused: 2,
      failed: 1,
      last_error: Some(String::from("no plate")),
    },
  };

  assert_eq!(
    GameHandlersRead::describe(vec![failing]).lines,
    ["before hit: armour of addon, called 7, refused 2, failed 1: no plate"]
  );
}

#[test]
fn says_that_no_script_handles_an_event() {
  let answer: ConsoleAnswer = wait_line(&mut ServerConsole::over(hooked_state()).ask("handlers"));

  assert_eq!(answer.lines, ["No script handles an event"]);
}
