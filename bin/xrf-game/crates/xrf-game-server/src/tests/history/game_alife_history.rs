use std::time::{Duration, Instant};

use xrf_collections::BTreeSet;
use xrf_game_alife::{AlifeEvent, AlifeStatus, AlifeSwitchDirection};
use xrf_game_hooks::ObjectEvent;
use xrf_game_loop::{GameLoop, LoopSession};
use xrf_game_objects::ObjectId;
use xrf_game_state::fixtures::fixture_states::{start_loop, state};
use xrf_game_state::{GameEvent, GameState};

use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::read::events::game_event_histories::GameEventHistories;

const WAIT: Duration = Duration::from_secs(5);

fn online(index: u32) -> AlifeEvent {
  AlifeEvent::Switched {
    id: ObjectId::of_index(index),
    direction: AlifeSwitchDirection::Online,
  }
}

#[test]
fn holds_nothing_before_the_first_event() {
  let history: GameAlifeHistory = GameAlifeHistory::default();

  assert_eq!(history.get_revision(), 0);
  assert_eq!(history.get_dropped(), 0);
  assert_eq!(history.get_oldest_tick(), None);
  assert_eq!(history.get_newest_tick(), None);
  assert_eq!(history.iter_newest().count(), 0);
}

#[test]
fn keeps_the_last_events_in_the_order_told_letting_the_oldest_go_and_counting_them() {
  let mut history: GameAlifeHistory = GameAlifeHistory::default();
  let told: u64 = GameAlifeHistory::CAPACITY as u64 + 3;

  for tick in 0..told {
    history.keep(tick, online(u32::try_from(tick % 100).expect("a small index")));
  }

  assert_eq!(history.get_revision(), told);
  assert_eq!(history.get_dropped(), 3, "the three oldest let go");
  assert_eq!(history.get_oldest_tick(), Some(3));
  assert_eq!(history.get_newest_tick(), Some(told - 1));

  let ticks: Vec<u64> = history.iter_newest().map(|kept| kept.tick).collect();

  assert_eq!(ticks.len(), GameAlifeHistory::CAPACITY, "held to its capacity");
  assert_eq!(ticks.first(), Some(&(told - 1)), "the newest first");
  assert!(ticks.windows(2).all(|pair| pair[0] > pair[1]), "in the order told");
}

#[test]
fn empties_the_histories_once_a_load_replaced_the_game() {
  let mut histories: GameEventHistories = GameEventHistories::default();

  histories.alife.keep(500, online(1));
  histories.follow_restores(0);

  assert_eq!(histories.alife.get_newest_tick(), Some(500), "no load yet");

  let before: u64 = histories.alife.get_revision();

  histories.follow_restores(1);

  assert_eq!(histories.alife.iter_newest().count(), 0);
  assert!(
    histories.alife.get_revision() > before,
    "a view reads the empty history"
  );

  histories.alife.keep(20, online(2));
  histories.follow_restores(1);

  assert_eq!(
    histories.alife.get_newest_tick(),
    Some(20),
    "the loaded game's own events stay"
  );
}

#[test]
fn keeps_each_event_a_step_told_once_with_the_tick_that_told_it() {
  let game: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let deadline: Instant = Instant::now() + WAIT;

  // The first A-Life update brings the objects near the player online.
  let status: AlifeStatus = loop {
    let status: AlifeStatus = game
      .snapshot(|stepper| {
        let state: &GameState = stepper.get_state();

        state
          .world
          .stores
          .alife
          .get_status(&state.static_data.alife, &state.world.objects)
      })
      .recv_timeout(WAIT)
      .expect("the loop answers");

    if status.last_switch.tick.is_some() {
      break status;
    }

    assert!(Instant::now() < deadline, "A-Life never swept");
    std::thread::sleep(Duration::from_millis(5));
  };
  let mut history: GameAlifeHistory = GameAlifeHistory::default();

  // Taken as play does each frame.
  for told in game.get_events().take() {
    if let GameEvent::Alife(event) = told.event {
      history.keep(told.tick, event);
    }
  }

  let objects: BTreeSet<ObjectId> = history.iter_newest().map(|kept| kept.event.get_object()).collect();

  assert!(status.online > 0, "the field near the player went online");
  assert_eq!(
    history.get_revision(),
    status.online as u64,
    "an event an object online"
  );
  assert_eq!(objects.len(), status.online, "each object told once");
  assert!(
    history.iter_newest().all(|kept| kept.tick == 0
      && kept.event
        == AlifeEvent::Switched {
          id: kept.event.get_object(),
          direction: AlifeSwitchDirection::Online,
        }),
    "each stamped with the tick of A-Life's first update, which swept at the game's first tick"
  );
  assert!(
    game
      .get_events()
      .take()
      .iter()
      .all(|told| !matches!(told.event, GameEvent::Alife(_))),
    "told once: the later updates switch nothing of a field the player hovers over"
  );
}
