//! Developer tool drawing into the view: the outline sent once on change and cleared, undrawn objects marked, the actor
//! marker while the view is elsewhere, kinds read from the state while any is drawn, level volumes switched, and
//! overlays sent only on change.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_combat::ViewState;
use xrf_game_loop::{GameLoop, LoopClock, LoopFrame, LoopSession, LoopStepper};
use xrf_game_movement::{MovementCamera, MovementInputState, MovementMode, WalkStance};
use xrf_game_objects::ObjectId;
use xrf_game_settings::GameSettings;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderDebugView, RenderOverlay, RenderSelection, RenderSelectionTarget};
use xrf_spawn::ClsId;
use xrf_world::WorldObjectMobility;

use crate::devtools::game_panel_outline::GamePanelOutline;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_colors::GameDrawColors;
use crate::draw::game_draw_context::GameDrawContext;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::draw::game_drawing::GameDrawing;
use crate::render::game_draw_view::GameDrawView;
use crate::state::game_frame::GameFrame;
use crate::state::game_inventory_frame::GameInventoryFrame;
use crate::state::game_pose::GamePose;
use crate::state::game_state::GameState;
use crate::tests::fixtures::{LEVEL, NOTHING_DRAWN, record, state};
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// Upper bound for every wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// One message sent to a view.
#[derive(Clone, Debug, PartialEq)]
enum Sent {
  Select(Option<RenderSelection>),
  Draw(Vec<RenderOverlay>),
  Volumes(bool),
  DebugView(RenderDebugView),
}

/// View double keeping what it was sent, in order.
#[derive(Default)]
struct KeptView {
  sent: RefCell<Vec<Sent>>,
}

impl KeptView {
  /// Takes what was sent since the last call.
  fn take(&self) -> Vec<Sent> {
    std::mem::take(&mut *self.sent.borrow_mut())
  }
}

impl GameDrawView for KeptView {
  fn select(&self, selection: Option<RenderSelection>) {
    self.sent.borrow_mut().push(Sent::Select(selection));
  }

  fn draw(&self, overlays: Vec<RenderOverlay>) {
    self.sent.borrow_mut().push(Sent::Draw(overlays));
  }

  fn show_volumes(&self, is_shown: bool, _: &GameSettings) {
    self.sent.borrow_mut().push(Sent::Volumes(is_shown));
  }

  fn show_debug_view(&self, view: RenderDebugView, _: &GameSettings) {
    self.sent.borrow_mut().push(Sent::DebugView(view));
  }
}

/// Actor feet in the frames below.
const FEET: Vec3 = Vec3::new(10.0, 2.0, 30.0);

/// Creates a frame with the actor at `FEET`, object 3 online on its own and object 4 held by 3.
fn frame() -> LoopFrame<GameFrame> {
  let pose = |index: u32, holder: Option<u32>| GamePose {
    id: ObjectId::of_index(index),
    position: Vec3::new(f32::from(u16::try_from(index).expect("it fits")), 0.0, 0.0),
    direction: Vec3::ZERO,
    holder: holder.map(ObjectId::of_index),
    teleports: 0,
    motion: None,
    visual: None,
    class: ClsId::OPhysS,
  };

  LoopFrame {
    tick: 1,
    state: GameFrame {
      camera: MovementCamera::default(),
      view: ViewState::default(),
      teleports: 0,
      held: MovementInputState::default(),
      feet: FEET,
      mode: MovementMode::Fly,
      stance: WalkStance::Standing,
      lean: 0.0,
      control: 0.0,
      gait: None,
      ground: None,
      time_of_day: 0.0,
      elapsed: 0,
      time_factor: 1.0,
      poses: vec![pose(3, None), pose(4, Some(3))],
      level_entered: 0,
      graph_level: None,
      player: ObjectId::of_index(99),
      active_item: None,
      weapon: None,
      condition: None,
      inventory: GameInventoryFrame::default(),
      searchable: Vec::new(),
      looked_at: None,
    },
  }
}

/// Creates looks for objects 3 and 4.
fn object_visuals() -> GameObjectVisuals {
  GameObjectVisuals::new([3, 4].map(|index| GameObjectVisual {
    id: ObjectId::of_index(index),
    visual: Arc::from("crate"),
    pose: None,
    group: None,
    mobility: WorldObjectMobility::Static,
  }))
}

/// Creates a build lend with nothing drawn, outlined or running, and the actor view.
fn lend(settings: &GameSettings) -> GameDrawContext<'_> {
  GameDrawContext {
    kinds: &NOTHING_DRAWN,
    debug_view: GameDebugView::Final,
    outline: None,
    game_loop: None,
    latest: None,
    object_visuals: None,
    is_actor_view_target: true,
    settings,
    now: Instant::now(),
  }
}

/// Creates the outline of object `index`, placed at `position` when a read placed it.
fn outline(index: u32, position: Option<Vec3>) -> Option<GamePanelOutline> {
  Some(GamePanelOutline {
    id: ObjectId::of_index(index),
    position,
  })
}

/// Returns the selection message of the object in `slot`, as the outline sends it.
fn selection(slot: u32) -> Sent {
  Sent::Select(Some(RenderSelection {
    target: RenderSelectionTarget::Spawn { object: slot },
    color: GameDrawColors::SELECTION,
  }))
}

/// Returns the overlays in `sent`, in order.
fn get_overlays(sent: Vec<Sent>) -> Vec<Vec<RenderOverlay>> {
  sent
    .into_iter()
    .filter_map(|sent| match sent {
      Sent::Draw(overlays) => Some(overlays),
      Sent::Select(_) | Sent::Volumes(_) | Sent::DebugView(_) => None,
    })
    .collect()
}

#[test]
fn outlines_the_inspected_object_by_its_slot_as_it_is_inspected_and_never_again_while_it_is_read() {
  let view: KeptView = KeptView::default();
  let mut drawing: GameDrawing = GameDrawing::default();
  let settings: GameSettings = GameSettings::default();
  let latest: LoopFrame<GameFrame> = frame();
  let object_visuals: GameObjectVisuals = object_visuals();
  let lend = |outline: Option<GamePanelOutline>| GameDrawContext {
    outline,
    latest: Some(&latest),
    object_visuals: Some(&object_visuals),
    ..lend(&settings)
  };

  // Asked: outlined at once, before any read placed it.
  drawing.update(&view, &lend(outline(3, None)));
  assert_eq!(view.take(), [selection(3)]);

  // Its reads come and come again: nothing more is sent, the object being drawn.
  for _ in 0..3 {
    drawing.update(&view, &lend(outline(3, Some(Vec3::new(3.0, 0.0, 0.0)))));
  }

  assert_eq!(view.take(), []);

  // Another object asked: outlined in its place.
  drawing.update(&view, &lend(outline(4, None)));
  assert_eq!(view.take(), [selection(4)]);
}

#[test]
fn clears_the_outline_once_as_the_object_goes_or_the_inspector_shuts() {
  let view: KeptView = KeptView::default();
  let mut drawing: GameDrawing = GameDrawing::default();
  let settings: GameSettings = GameSettings::default();
  let lend = |outline: Option<GamePanelOutline>| GameDrawContext {
    outline,
    ..lend(&settings)
  };

  drawing.update(&view, &lend(outline(3, None)));
  view.take();

  // Gone, or the inspector shut: no outline is lent, which clears it once.
  drawing.update(&view, &lend(None));
  drawing.update(&view, &lend(None));
  assert_eq!(view.take(), [Sent::Select(None)]);
}

#[test]
fn marks_an_outlined_object_nothing_draws_where_its_read_placed_it() {
  let view: KeptView = KeptView::default();
  let mut drawing: GameDrawing = GameDrawing::default();
  let settings: GameSettings = GameSettings::default();
  let latest: LoopFrame<GameFrame> = frame();
  let object_visuals: GameObjectVisuals = object_visuals();
  let place: Vec3 = Vec3::new(5.0, 1.0, 7.0);
  let lend = |index: u32| GameDrawContext {
    outline: outline(index, Some(place)),
    latest: Some(&latest),
    object_visuals: Some(&object_visuals),
    ..lend(&settings)
  };

  // Drawn on its own: outlined, no mark.
  drawing.update(&view, &lend(3));
  assert!(get_overlays(view.take()).is_empty());

  // Held by another, so not drawn: a disc and a tick where its read placed it, mirrored into the renderer's space.
  drawing.update(&view, &lend(4));

  let sent: Vec<Vec<RenderOverlay>> = get_overlays(view.take());

  assert_eq!(sent.len(), 1);
  assert!(sent[0].contains(&RenderOverlay::Points {
    positions: vec![[5.0, 1.0, -7.0]],
    color: GameDrawColors::SELECTION,
    size: 16.0,
    is_depth_tested: false,
  }));

  // Offline, or with no object visual: marked too, the same mark, so nothing is sent again.
  drawing.update(
    &view,
    &GameDrawContext {
      outline: outline(9, Some(place)),
      ..lend(4)
    },
  );
  assert!(get_overlays(view.take()).is_empty());
}

#[test]
fn marks_the_actor_where_its_feet_stand_only_while_the_view_follows_anything_else() {
  let view: KeptView = KeptView::default();
  let mut drawing: GameDrawing = GameDrawing::default();
  let settings: GameSettings = GameSettings::default();
  let latest: LoopFrame<GameFrame> = frame();
  let lend = |is_actor_view_target: bool| GameDrawContext {
    latest: Some(&latest),
    is_actor_view_target,
    ..lend(&settings)
  };

  // Following the actor: nothing drawn, nothing sent.
  drawing.update(&view, &lend(true));
  assert_eq!(view.take(), []);

  // Following a free camera: a post up from the feet and a ring round them, through what stands in front.
  drawing.update(&view, &lend(false));

  let sent: Vec<Sent> = view.take();
  let [Sent::Draw(overlays)] = sent.as_slice() else {
    panic!("one set of overlays, not {sent:?}");
  };
  let RenderOverlay::Lines {
    segments,
    is_depth_tested,
    ..
  } = &overlays[0]
  else {
    panic!("the post and the ring first, not {:?}", overlays[0]);
  };

  assert!(!is_depth_tested);
  assert_eq!(segments[0].ends, [[10.0, 2.0, -30.0], [10.0, 32.0, -30.0]]);
  assert!(
    segments[1..]
      .iter()
      .all(|segment| (segment.ends[0][1] - 2.0).abs() < 1e-5 && segment.colors[0] == GameDrawColors::ACTOR)
  );

  // Still elsewhere, the actor unmoved: sent once. Back on the actor: cleared at once.
  drawing.update(&view, &lend(false));
  assert_eq!(view.take(), []);
  drawing.update(&view, &lend(true));
  assert_eq!(view.take(), [Sent::Draw(Vec::new())]);
}

#[test]
fn draws_a_kind_once_read_sends_it_only_as_it_changes_and_clears_it_as_the_last_kind_goes() {
  let mut field: GameState = state();
  let smart: Vec3 = Vec3::new(40.0, 1.0, 40.0);

  field
    .world
    .objects
    .create(
      record(String::from("smart"), ClsId::SmrtTrrn, smart, u16::MAX),
      Some(LEVEL),
    )
    .expect("an id");

  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let game: GameLoop<GameState> =
    GameLoop::start(LoopStepper::new(clock.get_step(), field), clock, LoopSession::default()).expect("the loop starts");
  let view: KeptView = KeptView::default();
  let mut drawing: GameDrawing = GameDrawing::default();
  let settings: GameSettings = GameSettings::default();
  let smarts: BTreeSet<GameDrawKind> = BTreeSet::from([GameDrawKind::Smarts]);
  let deadline: Instant = Instant::now() + WAIT;

  // Nothing drawn: nothing sent, a game running or not.
  drawing.update(
    &view,
    &GameDrawContext {
      game_loop: Some(&game),
      ..lend(&settings)
    },
  );
  assert_eq!(view.take(), []);

  // Smart terrains drawn: a post up from each once the state was read.
  let mut sent: Vec<Vec<RenderOverlay>> = Vec::new();

  while sent.is_empty() {
    assert!(Instant::now() < deadline, "the state was never read");
    std::thread::sleep(Duration::from_millis(5));
    drawing.update(
      &view,
      &GameDrawContext {
        kinds: &smarts,
        game_loop: Some(&game),
        ..lend(&settings)
      },
    );
    sent = get_overlays(view.take());
  }

  assert_eq!(sent.len(), 1);
  assert!(sent[0].iter().any(|overlay| matches!(
    overlay,
    RenderOverlay::Lines { segments, is_depth_tested: false, .. }
      if segments[0].ends == [[40.0, 1.0, -40.0], [40.0, 16.0, -40.0]]
        && segments[0].colors[0] == GameDrawColors::SMART
  )));

  // Read again and again while drawn, nothing moving: never sent again.
  for _ in 0..20 {
    std::thread::sleep(Duration::from_millis(20));
    drawing.update(
      &view,
      &GameDrawContext {
        kinds: &smarts,
        game_loop: Some(&game),
        now: Instant::now(),
        ..lend(&settings)
      },
    );
  }

  assert!(get_overlays(view.take()).is_empty());

  // The last kind gone: cleared at once.
  drawing.update(
    &view,
    &GameDrawContext {
      game_loop: Some(&game),
      ..lend(&settings)
    },
  );
  assert_eq!(view.take(), [Sent::Draw(Vec::new())]);
}

#[test]
fn shows_the_level_volumes_through_the_view_as_the_kind_turns_and_reads_nothing_for_them() {
  let view: KeptView = KeptView::default();
  let mut drawing: GameDrawing = GameDrawing::default();
  let settings: GameSettings = GameSettings::default();
  let volumes: BTreeSet<GameDrawKind> = BTreeSet::from([GameDrawKind::Volumes]);
  let lend_volumes = || GameDrawContext {
    kinds: &volumes,
    ..lend(&settings)
  };

  drawing.update(&view, &lend_volumes());
  drawing.update(&view, &lend_volumes());
  assert_eq!(view.take(), [Sent::Volumes(true)], "shown once, no overlay");
  drawing.update(&view, &lend(&settings));
  assert_eq!(view.take(), [Sent::Volumes(false)]);
}

#[test]
fn shows_a_debug_view_through_the_view_once_as_it_is_chosen_and_the_normal_picture_once_as_it_goes() {
  let view: KeptView = KeptView::default();
  let mut drawing: GameDrawing = GameDrawing::default();
  let settings: GameSettings = GameSettings::default();
  let lend_view = |debug_view: GameDebugView| GameDrawContext {
    debug_view,
    ..lend(&settings)
  };

  drawing.update(&view, &lend_view(GameDebugView::Final));
  assert_eq!(view.take(), [], "the normal picture asks nothing at start");

  drawing.update(&view, &lend_view(GameDebugView::AiLinks));
  drawing.update(&view, &lend_view(GameDebugView::AiLinks));
  assert_eq!(
    view.take(),
    [Sent::DebugView(RenderDebugView::AiLinks)],
    "asked once, no overlay"
  );

  drawing.update(&view, &lend_view(GameDebugView::Final));
  assert_eq!(view.take(), [Sent::DebugView(RenderDebugView::Final)]);
}
