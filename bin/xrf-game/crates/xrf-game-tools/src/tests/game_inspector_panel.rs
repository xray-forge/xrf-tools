use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_behaviour::{CreatureMemory, Sense, Stimulus};
use xrf_game_devtools::{DevtoolsAnswerAge, DevtoolsInspector};
use xrf_game_loop::{GameLoop, LoopSession};
use xrf_game_objects::{ObjectId, ObjectRecord, PlacementKey};
use xrf_game_overlay::OverlayViewClick;
use xrf_game_presentation::{GameFrameTimes, GamePickView};
use xrf_game_server::fixtures::fixture_damage_history::damage_history;
use xrf_game_server::{GameEventHistories, GameObjectReference};
use xrf_game_settings::{GameLoadedSettings, GameSettingsStore};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::{LEVEL, player_id, record, start_loop, state};
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderLevelHit, RenderPick};

use crate::devtools::game_inspector_panel::GameInspectorPanel;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::devtools::game_panel_outline::GamePanelOutline;
use crate::devtools::game_panel_request::GamePanelRequest;
use crate::devtools::game_panel_source::GamePanelSource;
use crate::tests::fixtures::{StubView, create_lent};

const WAIT: Duration = Duration::from_secs(5);

const CLICK: OverlayViewClick = OverlayViewClick { x: 960.0, y: 700.0 };

struct PickedView {
  hit: Option<RenderLevelHit>,
}

impl GamePickView for PickedView {
  fn pick(&self, _: OverlayViewClick) -> Receiver<XrfResult<RenderPick>> {
    let (reply, answer) = mpsc::channel();

    // The receiver may be gone.
    let _ = reply.send(Ok(RenderPick {
      frame: 1,
      hit: self.hit,
    }));

    answer
  }
}

struct Lending {
  store: GameSettingsStore,
  frame_times: Mutex<GameFrameTimes>,
}

impl Lending {
  fn new() -> Self {
    Self {
      store: GameSettingsStore::new(GameLoadedSettings::default(), Vec::new()),
      frame_times: Mutex::new(GameFrameTimes::default()),
    }
  }

  fn lend<'a>(&'a self, game_loop: &'a GameLoop<GameState>, pick_view: &'a dyn GamePickView) -> GamePanelContext<'a> {
    GamePanelContext {
      pick_view,
      game_loop: Some(game_loop),
      ..create_lent(&self.store, &self.frame_times)
    }
  }
}

#[test]
fn says_nothing_is_inspected_before_a_pick_or_an_ask() {
  let game: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let lending: Lending = Lending::new();
  let mut panel: GameInspectorPanel = GameInspectorPanel::default();

  panel.fill(&lending.lend(&game, &StubView));

  let inspector: &mut DevtoolsInspector = panel.get_view_mut().get_inspector_mut();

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
  let mut struck: GameState = state();

  struck.world.stores.memories.insert(
    ObjectId::of_index(3),
    CreatureMemory {
      stimuli: vec![Stimulus {
        subject: player_id(),
        sense: Sense::Hit,
        tick: 0,
        position: Vec3::ZERO,
        strength: 0.5,
      }],
    },
    0,
  );

  let game: GameLoop<GameState> = start_loop(struck, LoopSession::default());
  let lending: Lending = Lending::new();
  let view: PickedView = PickedView {
    hit: Some(RenderLevelHit::Spawn {
      object: 3,
      point: [0.0, 1.0, -60.0],
      depth: 60.0,
    }),
  };
  let mut panel: GameInspectorPanel = GameInspectorPanel::default();

  panel.fill(&GamePanelContext {
    click: Some(CLICK),
    ..lending.lend(&game, &view)
  });

  let deadline: Instant = Instant::now() + WAIT;
  let mut requests: Vec<GamePanelRequest> = panel.take_requests();

  while panel.get_view_mut().get_inspector_mut().object.is_empty() {
    assert!(Instant::now() < deadline, "the slot was never read");
    std::thread::sleep(Duration::from_millis(5));
    panel.fill(&lending.lend(&game, &view));
    requests.extend(panel.take_requests());
  }

  let inspector: &mut DevtoolsInspector = panel.get_view_mut().get_inspector_mut();

  assert_eq!(inspector.picked.as_deref(), Some("Picked 3 in slot 3"));
  assert_eq!(inspector.object[0], "3 stalker_3: stalker");
  assert_eq!(inspector.place[0], "at x 0.00 y 0.00 z 60.00");
  assert_eq!(inspector.memory[1], "  strength 0.50, at x 0.00 y 0.00 z 0.00, tick 0");
  assert_eq!(inspector.absent, None);
  assert!(matches!(inspector.answer, Some(DevtoolsAnswerAge::Answered { .. })));
  assert_eq!(requests, [GamePanelRequest::Console(String::from("inspect 3"))]);
}

#[test]
fn says_a_pick_met_the_level_or_nothing_and_inspects_nothing() {
  let game: GameLoop<GameState> = start_loop(state(), LoopSession::default());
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

  panel.fill(&GamePanelContext {
    click: Some(CLICK),
    ..lending.lend(&game, &level)
  });

  assert_eq!(
    panel.get_view_mut().get_inspector_mut().picked.as_deref(),
    Some("Picked the level at x 1.0 y 2.0 z -3.0: no object there"),
    "in the engine's axes"
  );

  panel.fill(&GamePanelContext {
    click: Some(CLICK),
    ..lending.lend(&game, &StubView)
  });

  let inspector: &mut DevtoolsInspector = panel.get_view_mut().get_inspector_mut();

  assert_eq!(
    inspector.picked.as_deref(),
    Some("Picked nothing: nothing is drawn there")
  );
  assert!(inspector.object.is_empty());
  assert!(panel.take_requests().is_empty());

  // Inspecting another object clears the pick note.
  panel.fill(&GamePanelContext {
    inspected: Some(GameObjectReference::Id(ObjectId::of_index(3))),
    ..lending.lend(&game, &StubView)
  });

  assert_eq!(panel.get_view_mut().get_inspector_mut().picked, None);
}

#[test]
fn follows_the_object_asked_and_says_it_is_gone_once_its_id_is_let_go_keeping_its_last_read() {
  let standing: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let mut released: GameState = state();

  assert!(released.release(ObjectId::of_index(3)));

  // The same game later, without object 3.
  let after: GameLoop<GameState> = start_loop(released, LoopSession::default());
  let lending: Lending = Lending::new();
  let mut panel: GameInspectorPanel = GameInspectorPanel::default();
  let inspected: Option<GameObjectReference> = Some(GameObjectReference::Id(ObjectId::of_index(3)));
  let deadline: Instant = Instant::now() + WAIT;

  while panel.get_view_mut().get_inspector_mut().object.is_empty() {
    assert!(Instant::now() < deadline, "the object was never read");
    panel.fill(&GamePanelContext {
      inspected: inspected.clone(),
      ..lending.lend(&standing, &StubView)
    });
    std::thread::sleep(Duration::from_millis(5));
  }

  assert_eq!(
    panel.get_view_mut().get_inspector_mut().object[0],
    "3 stalker_3: stalker"
  );

  while panel.get_view_mut().get_inspector_mut().absent.is_none() {
    assert!(Instant::now() < deadline, "the object was never read again");
    panel.fill(&GamePanelContext {
      inspected: inspected.clone(),
      ..lending.lend(&after, &StubView)
    });
    std::thread::sleep(Duration::from_millis(5));
  }

  let inspector: &mut DevtoolsInspector = panel.get_view_mut().get_inspector_mut();

  assert_eq!(
    inspector.absent.as_deref(),
    Some("Gone: the registry let id 3 go; its last read shows below")
  );
  assert_eq!(inspector.object[0], "3 stalker_3: stalker", "its last read kept");
  assert!(
    panel.take_requests().is_empty(),
    "an object followed is not asked of the console again"
  );
}

#[test]
fn finds_a_named_object_once_and_inspects_its_id_through_the_console_saying_when_there_is_none() {
  let mut named: GameState = state();
  let pda: ObjectId = named
    .world
    .objects
    .create(
      ObjectRecord {
        placement: Some(PlacementKey::new(Some("shore"), "pda").expect("a key")),
        ..record(String::from("pda"), "af_medusa", Vec3::ZERO)
      },
      Some(*LEVEL),
    )
    .expect("a slot");
  let game: GameLoop<GameState> = start_loop(named, LoopSession::default());
  let lending: Lending = Lending::new();
  let mut panel: GameInspectorPanel = GameInspectorPanel::default();
  let mut look_for = |name: &str| {
    let deadline: Instant = Instant::now() + WAIT;

    loop {
      panel.fill(&GamePanelContext {
        inspected: Some(GameObjectReference::Name(String::from(name))),
        ..lending.lend(&game, &StubView)
      });

      if let Some(picked) = panel.get_view_mut().get_inspector_mut().picked.clone() {
        return (picked, panel.take_requests());
      }

      assert!(Instant::now() < deadline, "{name} was never looked for");
      std::thread::sleep(Duration::from_millis(5));
    }
  };

  assert_eq!(
    look_for("shore.door"),
    (
      String::from("No object 'shore.door': the registry holds none by that placement key or story id, or let it go"),
      Vec::new()
    )
  );
  assert_eq!(
    look_for("shore.pda"),
    (
      format!("Found {pda}"),
      vec![GamePanelRequest::Console(format!("inspect {pda}"))]
    )
  );
  assert_eq!(panel.get_outline().map(|outline| outline.id), Some(pda));
}

#[test]
fn outlines_the_object_shown_from_its_ask_placed_by_its_read_until_it_is_gone_or_the_panel_shuts() {
  let standing: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let mut released: GameState = state();

  assert!(released.release(ObjectId::of_index(3)));

  let after: GameLoop<GameState> = start_loop(released, LoopSession::default());
  let lending: Lending = Lending::new();
  let mut panel: GameInspectorPanel = GameInspectorPanel::default();
  let id: ObjectId = ObjectId::of_index(3);
  let deadline: Instant = Instant::now() + WAIT;

  assert_eq!(panel.get_outline(), None, "nothing shown, nothing outlined");

  // Outlined at once, and placed once a read came.
  panel.fill(&GamePanelContext {
    inspected: Some(GameObjectReference::Id(id)),
    ..lending.lend(&standing, &StubView)
  });
  assert_eq!(panel.get_outline(), Some(GamePanelOutline { id, position: None }));

  while panel.get_outline().is_some_and(|outline| outline.position.is_none()) {
    assert!(Instant::now() < deadline, "the object was never read");
    std::thread::sleep(Duration::from_millis(5));
    panel.fill(&GamePanelContext {
      inspected: Some(GameObjectReference::Id(id)),
      ..lending.lend(&standing, &StubView)
    });
  }

  assert_eq!(
    panel.get_outline(),
    Some(GamePanelOutline {
      id,
      position: Some(Vec3::new(0.0, 0.0, 60.0)),
    })
  );

  // Shutting the panel clears the outline, and reopening restores it.
  panel.shut();
  assert_eq!(panel.get_outline(), None);
  panel.fill(&GamePanelContext {
    inspected: Some(GameObjectReference::Id(id)),
    ..lending.lend(&standing, &StubView)
  });
  assert!(panel.get_outline().is_some());

  while panel.get_outline().is_some() {
    assert!(Instant::now() < deadline, "the object was never read gone");
    std::thread::sleep(Duration::from_millis(5));
    panel.fill(&GamePanelContext {
      inspected: Some(GameObjectReference::Id(id)),
      ..lending.lend(&after, &StubView)
    });
  }
}

#[test]
fn lists_the_last_hits_on_the_object_shown_and_none_of_another() {
  let game: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let lending: Lending = Lending::new();
  let mut panel: GameInspectorPanel = GameInspectorPanel::default();
  let histories: GameEventHistories = GameEventHistories {
    damage: damage_history(),
    ..GameEventHistories::default()
  };
  let mut list_hits = |id: u32| -> Vec<String> {
    panel.fill(&GamePanelContext {
      inspected: Some(GameObjectReference::Id(ObjectId::of_index(id))),
      histories: Some(&histories),
      ..lending.lend(&game, &StubView)
    });

    panel.get_view_mut().get_inspector_mut().hits.clone()
  };

  let hits: Vec<String> = list_hits(1);

  assert_eq!(
    hits,
    [
      "tick 20, by 2 with 7 on bip01_spine (body, torso): bullet 1.000 piercing 0.500",
      "  → vest 12 0.500 → protection (charm 13 protection_bullet +0.25) 0.250 → damage taken 0.125",
      "  takes 0.125 health, takes 0.062 stamina, wounds by 0.500; health 0.625",
      "tick 10, by 1: impact 0.250",
      "  takes 0.250 health; health 0.750",
    ],
    "the newest first, without the creature that the panel names, and no line of stages for the fall"
  );
  assert!(list_hits(3).is_empty());
  assert_eq!(list_hits(1).len(), 5);

  panel.shut();

  assert!(
    panel.get_view_mut().get_inspector_mut().hits.is_empty(),
    "a game started while the panel is shut has its own"
  );
}
