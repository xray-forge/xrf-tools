//! Tool drawings sent to the view, each only on change.

use std::cell::RefCell;
use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::BTreeSet;
use xrf_game_contract::{MovementInputState, ViewState};
use xrf_game_loop::{GameLoop, LoopClock, LoopFrame, LoopSession, LoopStepper};
use xrf_game_movement::{MovementCamera, MovementMode, WalkStance};
use xrf_game_objects::{ObjectId, ObjectTeleports, PlacementKey};
use xrf_game_presentation::{GameDrawView, GameObjectVisuals};
use xrf_game_settings::GameSettings;
use xrf_game_state::fixtures::fixture_states::{LEVEL, record, state};
use xrf_game_state::{GameFrame, GamePose, GameState};
use xrf_game_volumes::{LevelVolume, VolumeIndex, VolumePart, VolumePartShape};
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderDebugView, RenderOverlay, RenderSelection, RenderSelectionTarget};

use crate::devtools::game_panel_outline::GamePanelOutline;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_colors::GameDrawColors;
use crate::draw::game_draw_context::GameDrawContext;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::draw::game_drawing::GameDrawing;
use crate::tests::fixtures::NOTHING_DRAWN;

const WAIT: Duration = Duration::from_secs(5);

#[derive(Clone, Debug, PartialEq)]
enum Sent {
  Select(Option<RenderSelection>),
  Draw(Vec<RenderOverlay>),
  DebugView(RenderDebugView),
  LoseGpu,
}

#[derive(Default)]
struct KeptView {
  sent: RefCell<Vec<Sent>>,
}

impl KeptView {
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

  fn show_debug_view(&self, view: RenderDebugView, _: &GameSettings) {
    self.sent.borrow_mut().push(Sent::DebugView(view));
  }

  fn lose_gpu(&self) {
    self.sent.borrow_mut().push(Sent::LoseGpu);
  }
}

const FEET: Vec3 = Vec3::new(10.0, 2.0, 30.0);

fn frame() -> LoopFrame<GameFrame> {
  let pose = |index: u32, holder: Option<u32>| GamePose {
    id: ObjectId::of_index(index),
    position: Vec3::new(f32::from(u16::try_from(index).expect("it fits")), 0.0, 0.0),
    direction: Vec3::ZERO,
    holder: holder.map(ObjectId::of_index),
    teleports: ObjectTeleports::default(),
    motion: None,
    bones: None,
    visual: Some(Arc::from("crate")),
    appearance: None,
    light: None,
    creature_type: None,
    is_moving: false,
  };

  LoopFrame {
    tick: 1,
    restores: 0,
    state: GameFrame {
      camera: MovementCamera::default(),
      view: ViewState::default(),
      teleports: ObjectTeleports::default(),
      held: MovementInputState::default(),
      feet: FEET,
      mode: MovementMode::Fly,
      stance: WalkStance::Standing,
      lean: 0.0,
      control: 0.0,
      gait: None,
      is_limping: false,
      ground: None,
      time_of_day: 0.0,
      elapsed: 0,
      elapsed_per_tick: 10,
      time_factor: 1.0,
      poses: vec![pose(3, None), pose(4, Some(3))],
      flights: Vec::new(),
      level_entered: 0,
      graph_level: None,
      player: ObjectId::of_index(99),
      hand: None,
    },
  }
}

fn lend(settings: &GameSettings) -> GameDrawContext<'_> {
  GameDrawContext {
    kinds: &NOTHING_DRAWN,
    debug_view: GameDebugView::Final,
    gpu_losses: 0,
    outline: None,
    game_loop: None,
    latest: None,
    object_visuals: None,
    eye: None,
    is_actor_view_target: true,
    settings,
    now: Instant::now(),
  }
}

fn outline(index: u32, position: Option<Vec3>) -> Option<GamePanelOutline> {
  Some(GamePanelOutline {
    id: ObjectId::of_index(index),
    position,
  })
}

fn selection(slot: u32) -> Sent {
  Sent::Select(Some(RenderSelection {
    target: RenderSelectionTarget::Spawn { object: slot },
    color: GameDrawColors::SELECTION,
  }))
}

fn get_overlays(sent: Vec<Sent>) -> Vec<Vec<RenderOverlay>> {
  sent
    .into_iter()
    .filter_map(|sent| match sent {
      Sent::Draw(overlays) => Some(overlays),
      Sent::Select(_) | Sent::DebugView(_) | Sent::LoseGpu => None,
    })
    .collect()
}

#[test]
fn outlines_the_inspected_object_by_its_slot_as_it_is_inspected_and_never_again_while_it_is_read() {
  let view: KeptView = KeptView::default();
  let mut drawing: GameDrawing = GameDrawing::default();
  let settings: GameSettings = GameSettings::default();
  let latest: LoopFrame<GameFrame> = frame();
  let object_visuals: GameObjectVisuals = GameObjectVisuals::default();
  let lend = |outline: Option<GamePanelOutline>| GameDrawContext {
    outline,
    latest: Some(&latest),
    object_visuals: Some(&object_visuals),
    ..lend(&settings)
  };

  // Outlined at once, before a read placed the object.
  drawing.update(&view, &lend(outline(3, None)));
  assert_eq!(view.take(), [selection(3)]);

  // Later reads send nothing more, because the object is drawn.
  for _ in 0..3 {
    drawing.update(&view, &lend(outline(3, Some(Vec3::new(3.0, 0.0, 0.0)))));
  }

  assert_eq!(view.take(), []);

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

  // The outline is cleared once.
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
  let object_visuals: GameObjectVisuals = GameObjectVisuals::default();
  let place: Vec3 = Vec3::new(5.0, 1.0, 7.0);
  let lend = |index: u32| GameDrawContext {
    outline: outline(index, Some(place)),
    latest: Some(&latest),
    object_visuals: Some(&object_visuals),
    ..lend(&settings)
  };

  // Drawn, so outlined without a mark.
  drawing.update(&view, &lend(3));
  assert!(get_overlays(view.take()).is_empty());

  // Held by another object, so not drawn: a disc and a tick mark its position in renderer space.
  drawing.update(&view, &lend(4));

  let sent: Vec<Vec<RenderOverlay>> = get_overlays(view.take());

  assert_eq!(sent.len(), 1);
  assert!(sent[0].contains(&RenderOverlay::Points {
    positions: vec![[5.0, 1.0, -7.0]],
    color: GameDrawColors::SELECTION,
    size: 16.0,
    is_depth_tested: false,
  }));

  // Offline or without a visual, the mark is the same, so nothing is sent again.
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

  drawing.update(&view, &lend(true));
  assert_eq!(view.take(), []);

  // A post and a ring at the feet, drawn through occluders.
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

  // With the actor unmoved the marker is sent once, and it is cleared when the view returns to the actor.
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
    .create(record(String::from("smart"), "smart_terrain", smart), Some(*LEVEL))
    .expect("an id");

  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let game: GameLoop<GameState> =
    GameLoop::start(LoopStepper::new(clock.get_step(), field), clock, LoopSession::default()).expect("the loop starts");
  let view: KeptView = KeptView::default();
  let mut drawing: GameDrawing = GameDrawing::default();
  let settings: GameSettings = GameSettings::default();
  let smarts: BTreeSet<GameDrawKind> = BTreeSet::from([GameDrawKind::Smarts]);
  let deadline: Instant = Instant::now() + WAIT;

  drawing.update(
    &view,
    &GameDrawContext {
      game_loop: Some(&game),
      ..lend(&settings)
    },
  );
  assert_eq!(view.take(), []);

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

  // Nothing moves, so later reads send nothing.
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
fn draws_the_volumes_round_the_eye_and_not_the_player_and_clears_them_as_it_moves_away() {
  let mut field: GameState = state();
  let place: Vec3 = FEET + Vec3::X * 1000.0;
  let volume: LevelVolume = LevelVolume::place(
    PlacementKey::new(None, "camp").expect("a name"),
    place,
    Vec3::ZERO,
    &VolumePart {
      shapes: vec![VolumePartShape::Sphere {
        center: Vec3::ZERO,
        radius: 2.0,
      }],
    },
  )
  .expect("a volume");

  field.level.volumes = VolumeIndex::new(vec![volume]);

  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let game: GameLoop<GameState> =
    GameLoop::start(LoopStepper::new(clock.get_step(), field), clock, LoopSession::default()).expect("the loop starts");
  let latest: LoopFrame<GameFrame> = frame();
  let view: KeptView = KeptView::default();
  let mut drawing: GameDrawing = GameDrawing::default();
  let settings: GameSettings = GameSettings::default();
  let volumes: BTreeSet<GameDrawKind> = BTreeSet::from([GameDrawKind::Volumes]);
  let mut draw_from = |eye: Vec3| -> Vec<RenderOverlay> {
    let deadline: Instant = Instant::now() + WAIT;

    loop {
      assert!(Instant::now() < deadline, "nothing changed as the eye moved to {eye}");
      std::thread::sleep(Duration::from_millis(5));
      drawing.update(
        &view,
        &GameDrawContext {
          kinds: &volumes,
          game_loop: Some(&game),
          latest: Some(&latest),
          eye: Some(eye),
          ..lend(&settings)
        },
      );

      if let Some(overlays) = get_overlays(view.take()).pop() {
        return overlays;
      }
    }
  };

  assert!(matches!(
    draw_from(place).as_slice(),
    [RenderOverlay::Lines { segments, is_depth_tested: true, .. }]
      if segments[0].colors[0] == GameDrawColors::VOLUME
  ));
  assert_eq!(draw_from(FEET), []);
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

  drawing.update(&view, &lend_view(GameDebugView::Albedo));
  drawing.update(&view, &lend_view(GameDebugView::Albedo));
  assert_eq!(
    view.take(),
    [Sent::DebugView(RenderDebugView::Albedo)],
    "asked once, no overlay"
  );

  drawing.update(&view, &lend_view(GameDebugView::Final));
  assert_eq!(view.take(), [Sent::DebugView(RenderDebugView::Final)]);
}

#[test]
fn loses_the_gpu_once_for_each_time_it_is_asked() {
  let settings: GameSettings = GameSettings::default();
  let view: KeptView = KeptView::default();
  let mut drawing: GameDrawing = GameDrawing::default();

  for (gpu_losses, sent) in [(0, 0), (1, 1), (1, 0), (2, 1)] {
    drawing.update(
      &view,
      &GameDrawContext {
        gpu_losses,
        ..lend(&settings)
      },
    );

    assert_eq!(view.take(), vec![Sent::LoseGpu; sent]);
  }
}
