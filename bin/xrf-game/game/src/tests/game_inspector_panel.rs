use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_developer::{DeveloperAnswerAge, DeveloperInspector, DeveloperViewClick};
use xrf_game_loop::{GameLoop, LoopClock, LoopSession, LoopStepper};
use xrf_game_objects::ObjectId;
use xrf_game_settings::{GameSettings, GameSettingsStore};
use xrf_math::glam::Vec3;
use xrf_renderer::{RenderLevelHit, RenderPick};

use crate::developer::game_inspector_panel::GameInspectorPanel;
use crate::developer::game_panel_ask::GamePanelAsk;
use crate::developer::game_panel_lent::GamePanelLent;
use crate::developer::game_panel_outline::GamePanelOutline;
use crate::developer::game_panel_source::GamePanelSource;
use crate::draw::game_debug_view::GameDebugView;
use crate::render::game_frame_times::GameFrameTimes;
use crate::render::game_pick_view::GamePickView;
use crate::state::game_state::GameState;
use crate::tests::fixtures::{ACTOR_VIEW, NOTHING_DRAWN, StillView, state};

/// Longer than any of these waits should take, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// A click on the view, anywhere: the stub views answer the same wherever it lands.
const CLICK: DeveloperViewClick = DeveloperViewClick { x: 960.0, y: 700.0 };

/// A view whose every pick meets `hit`, answered at once.
struct PickedView {
  hit: Option<RenderLevelHit>,
}

impl GamePickView for PickedView {
  fn pick(&self, _: DeveloperViewClick) -> Receiver<XrfResult<RenderPick>> {
    let (reply, answer) = mpsc::channel();

    // The receiver holds the answer whatever becomes of the sender.
    let _ = reply.send(Ok(RenderPick {
      frame: 1,
      hit: self.hit,
    }));

    answer
  }
}

/// What a build lends the panel beside the loop and the view: the settings and the frame times, which it reads not.
struct Lending {
  store: GameSettingsStore,
  frame_times: Mutex<GameFrameTimes>,
}

impl Lending {
  fn new() -> Self {
    Self {
      store: GameSettingsStore::new(GameSettings::default(), Vec::new()),
      frame_times: Mutex::new(GameFrameTimes::default()),
    }
  }

  /// What a build lends now with `game_loop` running and `pick_view` drawn, no click and nothing asked to inspect.
  fn lend<'a>(&'a self, game_loop: &'a GameLoop<GameState>, pick_view: &'a dyn GamePickView) -> GamePanelLent<'a> {
    GamePanelLent {
      settings: &self.store,
      frame_times: &self.frame_times,
      weather_view: &StillView,
      pick_view,
      sound_view: &StillView,
      audio: None,
      game_loop: Some(game_loop),
      weather: None,
      frame_report: None,
      click: None,
      inspected: None,
      viewpoint: &ACTOR_VIEW,
      is_window_input: true,
      drawn: &NOTHING_DRAWN,
      debug_view: GameDebugView::Final,
      process_memory: None,
      now: Instant::now(),
    }
  }
}

/// A loop stepping `state`.
fn start(state: GameState) -> GameLoop<GameState> {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);

  GameLoop::start(LoopStepper::new(clock.get_step(), state), clock, LoopSession::default()).expect("the loop starts")
}

#[test]
fn says_nothing_is_inspected_before_a_pick_or_an_ask() {
  let game: GameLoop<GameState> = start(state());
  let lending: Lending = Lending::new();
  let mut panel: GameInspectorPanel = GameInspectorPanel::default();

  panel.fill(&lending.lend(&game, &StillView));

  let inspector: &mut DeveloperInspector = panel.get_view_mut().get_inspector_mut();

  assert_eq!(inspector.answer, None, "no read to wait for");
  assert!(
    inspector
      .absent
      .as_deref()
      .is_some_and(|absent| absent.starts_with("Nothing inspected"))
  );
  assert!(inspector.object.is_empty());
}

#[test]
fn picks_a_drawn_object_reading_its_slot_to_the_id_standing_there_and_inspects_it_through_the_console() {
  let game: GameLoop<GameState> = start(state());
  let lending: Lending = Lending::new();
  let view: PickedView = PickedView {
    hit: Some(RenderLevelHit::Spawn {
      object: 3,
      point: [0.0, 1.0, -60.0],
      depth: 60.0,
    }),
  };
  let mut panel: GameInspectorPanel = GameInspectorPanel::default();

  panel.fill(&GamePanelLent {
    click: Some(CLICK),
    ..lending.lend(&game, &view)
  });

  let deadline: Instant = Instant::now() + WAIT;
  let mut asks: Vec<GamePanelAsk> = panel.take_asks();

  while panel.get_view_mut().get_inspector_mut().object.is_empty() {
    assert!(Instant::now() < deadline, "the slot was never read");
    std::thread::sleep(Duration::from_millis(5));
    panel.fill(&lending.lend(&game, &view));
    asks.extend(panel.take_asks());
  }

  let inspector: &mut DeveloperInspector = panel.get_view_mut().get_inspector_mut();

  assert_eq!(inspector.picked.as_deref(), Some("Picked 3 in slot 3"));
  assert_eq!(inspector.object[0], "3 stalker_3: stalker, class AI_STL_S");
  assert_eq!(inspector.place[0], "at x 0.00 y 0.00 z 60.00");
  assert_eq!(inspector.absent, None);
  assert!(matches!(inspector.answer, Some(DeveloperAnswerAge::Answered { .. })));
  assert_eq!(asks, [GamePanelAsk::Console(String::from("inspect 3"))]);
}

#[test]
fn says_a_pick_met_the_level_or_nothing_and_inspects_nothing() {
  let game: GameLoop<GameState> = start(state());
  let lending: Lending = Lending::new();
  let mut panel: GameInspectorPanel = GameInspectorPanel::default();
  let level: PickedView = PickedView {
    hit: Some(RenderLevelHit::Surface {
      sector: 0,
      shader_id: 0,
      mesh: None,
      place: None,
      is_impostor: false,
      point: [1.0, 2.0, 3.0],
      depth: 4.0,
    }),
  };

  panel.fill(&GamePanelLent {
    click: Some(CLICK),
    ..lending.lend(&game, &level)
  });

  assert_eq!(
    panel.get_view_mut().get_inspector_mut().picked.as_deref(),
    Some("Picked the level at x 1.0 y 2.0 z -3.0: no object there"),
    "in the engine's axes"
  );

  panel.fill(&GamePanelLent {
    click: Some(CLICK),
    ..lending.lend(&game, &StillView)
  });

  let inspector: &mut DeveloperInspector = panel.get_view_mut().get_inspector_mut();

  assert_eq!(
    inspector.picked.as_deref(),
    Some("Picked nothing: nothing is drawn there")
  );
  assert!(inspector.object.is_empty());
  assert!(panel.take_asks().is_empty());

  // An object asked from elsewhere, a row of the A-Life panel or `inspect`, lets the pick's note go.
  panel.fill(&GamePanelLent {
    inspected: Some(ObjectId::of_index(3)),
    ..lending.lend(&game, &StillView)
  });

  assert_eq!(panel.get_view_mut().get_inspector_mut().picked, None);
}

#[test]
fn follows_the_object_asked_and_says_it_is_gone_once_its_id_is_let_go_keeping_its_last_read() {
  let standing: GameLoop<GameState> = start(state());
  let mut released: GameState = state();

  assert!(released.progress.objects.release(ObjectId::of_index(3)));

  // The same game a moment on, its object 3 let go: a panel asks whichever game's loop it is lent.
  let after: GameLoop<GameState> = start(released);
  let lending: Lending = Lending::new();
  let mut panel: GameInspectorPanel = GameInspectorPanel::default();
  let inspected: Option<ObjectId> = Some(ObjectId::of_index(3));
  let deadline: Instant = Instant::now() + WAIT;

  while panel.get_view_mut().get_inspector_mut().object.is_empty() {
    assert!(Instant::now() < deadline, "the object was never read");
    panel.fill(&GamePanelLent {
      inspected,
      ..lending.lend(&standing, &StillView)
    });
    std::thread::sleep(Duration::from_millis(5));
  }

  assert_eq!(
    panel.get_view_mut().get_inspector_mut().object[0],
    "3 stalker_3: stalker, class AI_STL_S"
  );

  // Read again once its period passed, four times a second.
  while panel.get_view_mut().get_inspector_mut().absent.is_none() {
    assert!(Instant::now() < deadline, "the object was never read again");
    panel.fill(&GamePanelLent {
      inspected,
      ..lending.lend(&after, &StillView)
    });
    std::thread::sleep(Duration::from_millis(5));
  }

  let inspector: &mut DeveloperInspector = panel.get_view_mut().get_inspector_mut();

  assert_eq!(
    inspector.absent.as_deref(),
    Some("Gone: the registry let id 3 go; its last read shows below")
  );
  assert_eq!(
    inspector.object[0], "3 stalker_3: stalker, class AI_STL_S",
    "its last read kept"
  );
  assert!(
    panel.take_asks().is_empty(),
    "an object followed is not asked of the console again"
  );
}

#[test]
fn outlines_the_object_shown_from_its_ask_placed_by_its_read_until_it_is_gone_or_the_panel_shuts() {
  let standing: GameLoop<GameState> = start(state());
  let mut released: GameState = state();

  assert!(released.progress.objects.release(ObjectId::of_index(3)));

  let after: GameLoop<GameState> = start(released);
  let lending: Lending = Lending::new();
  let mut panel: GameInspectorPanel = GameInspectorPanel::default();
  let id: ObjectId = ObjectId::of_index(3);
  let deadline: Instant = Instant::now() + WAIT;

  assert_eq!(panel.get_outline(), None, "nothing shown, nothing outlined");

  // Asked: outlined at once, placed once its read came.
  panel.fill(&GamePanelLent {
    inspected: Some(id),
    ..lending.lend(&standing, &StillView)
  });
  assert_eq!(panel.get_outline(), Some(GamePanelOutline { id, position: None }));

  while panel.get_outline().is_some_and(|outline| outline.position.is_none()) {
    assert!(Instant::now() < deadline, "the object was never read");
    std::thread::sleep(Duration::from_millis(5));
    panel.fill(&GamePanelLent {
      inspected: Some(id),
      ..lending.lend(&standing, &StillView)
    });
  }

  assert_eq!(
    panel.get_outline(),
    Some(GamePanelOutline {
      id,
      position: Some(Vec3::new(0.0, 0.0, 60.0)),
    })
  );

  // Shut: let go of; open again, outlined again.
  panel.shut();
  assert_eq!(panel.get_outline(), None);
  panel.fill(&GamePanelLent {
    inspected: Some(id),
    ..lending.lend(&standing, &StillView)
  });
  assert!(panel.get_outline().is_some());

  // Gone: let go of.
  while panel.get_outline().is_some() {
    assert!(Instant::now() < deadline, "the object was never read gone");
    std::thread::sleep(Duration::from_millis(5));
    panel.fill(&GamePanelLent {
      inspected: Some(id),
      ..lending.lend(&after, &StillView)
    });
  }
}
