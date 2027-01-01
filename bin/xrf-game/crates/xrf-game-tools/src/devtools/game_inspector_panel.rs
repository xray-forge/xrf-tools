use std::convert;
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_console::Pending;
use xrf_game_devtools::{DevtoolsAnswerAge, DevtoolsInspector, DevtoolsInspectorPanel, DevtoolsPanel};
use xrf_game_objects::ObjectId;
use xrf_game_overlay::OverlayViewClick;
use xrf_game_server::{
  GameDamageEventReading, GameDamageEventsReading, GameDamageHistory, GameInspectObject, GameInspectRead,
  GameObjectReference, GamePanelRead, GameServerLine,
};
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderLevelHit, RenderPick};

use crate::devtools::commands::game_inspect_command::GameInspectCommand;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::devtools::game_panel_outline::GamePanelOutline;
use crate::devtools::game_panel_request::GamePanelRequest;
use crate::devtools::game_panel_source::GamePanelSource;

/// Game side of the inspector: reads the last inspected object at most four times a second while open, one read in
/// flight.
///
/// A click on the view is picked asynchronously, and the slot it meets is resolved to an object id and inspected
/// through the console's `inspect`, as is an object that `inspect` names by its key. The object is outlined while the
/// panel is open until a read finds it gone.
pub(crate) struct GameInspectorPanel {
  view: DevtoolsInspectorPanel,
  read: GamePanelRead<GameInspectRead>,
  /// Pick in flight.
  pick: Option<Pending<XrfResult<RenderPick>>>,
  /// Named object looked for since an id was last inspected, so it is asked once.
  named: Option<GameObjectReference>,
  /// Shown object; `None` before the first.
  shown: Option<ObjectId>,
  /// Position from the last read; `None` before the first.
  place: Option<Vec3>,
  /// Whether the last read found the object missing from the registry.
  is_gone: bool,
  /// Object and revision of the history whose hits are shown.
  hits_shown: Option<(ObjectId, u64)>,
  /// Outlined object at the last fill; `None` while shut.
  outline: Option<GamePanelOutline>,
  requests: Vec<GamePanelRequest>,
}

impl Default for GameInspectorPanel {
  fn default() -> Self {
    Self {
      view: DevtoolsInspectorPanel::default(),
      read: GamePanelRead::every(Self::PERIOD),
      pick: None,
      named: None,
      shown: None,
      place: None,
      is_gone: false,
      hits_shown: None,
      outline: None,
      requests: Vec::new(),
    }
  }
}

impl GameInspectorPanel {
  /// Minimum gap between reads: four a second.
  const PERIOD: Duration = Duration::from_millis(250);

  /// Most hits listed, so that a fight does not push the sections below off the panel.
  const HITS: usize = 5;

  /// Message before anything is inspected.
  const NOTHING: &'static str = "Nothing inspected: in tools mode (F10) or with the console open, click an object on \
     the view or a row of the A-Life panel, or enter inspect <object>";

  pub(crate) fn get_view_mut(&mut self) -> &mut DevtoolsInspectorPanel {
    &mut self.view
  }

  /// Requests a pick of what the view draws under `click`, or shows the reason when no game runs.
  fn pick_at(&mut self, context: &GamePanelContext<'_>, click: OverlayViewClick) {
    let inspector: &mut DevtoolsInspector = self.view.get_inspector_mut();

    if context.game_loop.is_none() {
      inspector.picked = Some(String::from(GameServerLine::NO_GAME));

      return;
    }

    self.pick = Some(Pending::new(
      context.pick_view.pick(click),
      convert::identity,
      "The pick got no answer: the renderer stopped drawing the view",
    ));
    inspector.picked = Some(format!("Picking at {:.0}, {:.0}", click.x, click.y));
  }

  /// Takes an arrived pick: an object's slot is read from the loop, and any other result is only described.
  fn poll_pick(&mut self, context: &GamePanelContext<'_>) {
    let Some(answer) = self.pick.as_mut().and_then(|pick| pick.try_take(context.now)) else {
      return;
    };

    self.pick = None;

    let picked: String = match answer {
      Ok(Ok(RenderPick {
        hit: Some(RenderLevelHit::Spawn { object, .. }),
        ..
      })) => match context.game_loop {
        Some(game_loop) => {
          self.read.ask(
            game_loop,
            GameInspectRead {
              target: GameObjectReference::Slot(object),
            },
            context.now,
          );

          format!("Picked slot {object}: reading the object standing in it")
        }
        None => String::from(GameServerLine::NO_GAME),
      },
      // The renderer's space is the engine's mirrored through `z`; readouts use the engine's axes.
      Ok(Ok(RenderPick {
        hit: Some(RenderLevelHit::Surface { point, .. } | RenderLevelHit::Helper { point, .. }),
        ..
      })) => format!(
        "Picked the level at x {:.1} y {:.1} z {:.1}: no object there",
        point[0], point[1], -point[2]
      ),
      Ok(Ok(RenderPick { hit: None, .. })) => String::from("Picked nothing: nothing is drawn there"),
      Ok(Err(error)) => format!("The pick failed: {error}"),
      Err(lost) => lost,
    };

    self.view.get_inspector_mut().picked = Some(picked);
  }

  /// Switches to the last inspected object when it changed, reading it at once and clearing the pick note.
  fn follow(&mut self, context: &GamePanelContext<'_>) {
    let id: ObjectId = match &context.inspected {
      Some(GameObjectReference::Id(id)) => *id,
      Some(target) => return self.find_named(context, target),
      None => return,
    };

    self.named = None;

    if self.shown == Some(id) {
      return;
    }

    let inspector: &mut DevtoolsInspector = self.view.get_inspector_mut();

    // The pick note belongs to the previous object: a picked object is already shown before it is inspected.
    self.shown = Some(id);
    self.place = None;
    self.is_gone = false;
    inspector.picked = None;
    inspector.absent = None;
    Self::show_lines(inspector, None);

    if let Some(game_loop) = context.game_loop {
      self.read.ask(
        game_loop,
        GameInspectRead {
          target: GameObjectReference::Id(id),
        },
        context.now,
      );
    }
  }

  /// Reads the object `target` names once, whose id then becomes the inspected one.
  fn find_named(&mut self, context: &GamePanelContext<'_>, target: &GameObjectReference) {
    if self.named.as_ref() == Some(target) {
      return;
    }

    if let Some(game_loop) = context.game_loop {
      self.named = Some(target.clone());
      self.view.get_inspector_mut().picked = None;
      self
        .read
        .ask(game_loop, GameInspectRead { target: target.clone() }, context.now);
    }
  }

  /// Takes an arrived read.
  ///
  /// An object found by its slot or name becomes shown and is inspected through the console. The shown object is
  /// refreshed, or marked gone with its last lines kept.
  fn poll_read(&mut self, now: Instant) {
    if !self.read.poll(now) {
      return;
    }

    let Some(report) = self.read.get_report() else {
      return;
    };
    let inspector: &mut DevtoolsInspector = self.view.get_inspector_mut();

    match (&report.target, &report.object) {
      (GameObjectReference::Slot(_) | GameObjectReference::Name(_), Some(object)) => {
        inspector.picked = Some(match &report.target {
          GameObjectReference::Slot(slot) => format!("Picked {} in slot {slot}", object.id),
          _ => format!("Found {}", object.id),
        });
        inspector.absent = None;
        Self::show_lines(inspector, Some(object));
        self.shown = Some(object.id);
        self.place = Some(Vec3::from_array(object.position_m));
        self.is_gone = false;
        match GameInspectCommand::create_object_line(object.id) {
          Ok(line) => self.requests.push(GamePanelRequest::Console(line)),
          Err(error) => log::error!("The picked object's inspect line is refused: {error}"),
        }
      }
      (GameObjectReference::Slot(_) | GameObjectReference::Name(_), None) => {
        inspector.picked = Some(report.target.describe_missing());
      }
      (GameObjectReference::Id(id), object) if self.shown == Some(*id) => {
        self.place = object.as_ref().map(|object| Vec3::from_array(object.position_m));
        self.is_gone = object.is_none();

        if let Some(object) = object {
          inspector.absent = None;
          Self::show_lines(inspector, Some(object));
        } else if inspector.object.is_empty() {
          inspector.absent = Some(report.target.describe_missing());
        } else {
          inspector.absent = Some(format!("Gone: the registry let id {id} go; its last read shows below"));
        }
      }
      (GameObjectReference::Id(_), _) => {}
    }
  }

  /// Shows `object`'s lines by section in `inspector`, or clears them.
  fn show_lines(inspector: &mut DevtoolsInspector, object: Option<&GameInspectObject>) {
    inspector.object = object.map_or_else(Vec::new, GameInspectObject::describe_object);
    inspector.place = object.map_or_else(Vec::new, GameInspectObject::describe_place);
    inspector.relations = object.map_or_else(Vec::new, GameInspectObject::describe_relations);
    inspector.schedule = object.map_or_else(Vec::new, GameInspectObject::describe_schedule);
    inspector.concerns = object.map_or_else(Vec::new, GameInspectObject::describe_concerns);
    inspector.health = object.map_or_else(Vec::new, GameInspectObject::describe_health);
    inspector.weapon = object.map_or_else(Vec::new, GameInspectObject::describe_attacks);
    inspector.projectile = object.map_or_else(Vec::new, GameInspectObject::describe_projectile);
    inspector.fall = object.map_or_else(Vec::new, GameInspectObject::describe_rigid_body);
    inspector.effects = object.map_or_else(Vec::new, GameInspectObject::describe_effects);
    inspector.worn = object.map_or_else(Vec::new, GameInspectObject::describe_worn);
    inspector.attributes = object.map_or_else(Vec::new, GameInspectObject::describe_attributes);
    inspector.memory = object.map_or_else(Vec::new, GameInspectObject::describe_memory);
  }

  /// Lists the last hits on the shown object from `history`, when the object or the history changed.
  fn show_hits(&mut self, history: Option<&GameDamageHistory>) {
    let source: Option<(ObjectId, u64)> = self.shown.zip(history.map(GameDamageHistory::get_revision));

    if source == self.hits_shown {
      return;
    }

    self.hits_shown = source;
    self.view.get_inspector_mut().hits = self
      .shown
      .zip(history)
      .map(|(shown, history)| GameDamageEventsReading::of(history, Some(shown.get_raw()), None, Self::HITS))
      .map_or_else(Vec::new, |reading| {
        reading
          .events
          .iter()
          .flat_map(GameDamageEventReading::describe_lines)
          .collect()
      });
  }

  /// Returns the age of `shown`'s data: waiting before the first read, lost once the loop stopped.
  fn find_answer_age(&self, shown: ObjectId, now: Instant) -> DevtoolsAnswerAge {
    if self.read.is_lost() {
      return DevtoolsAnswerAge::Lost;
    }

    match (self.read.get_report(), self.read.get_age(now)) {
      (Some(report), Some(age)) if report.is_of(shown) => DevtoolsAnswerAge::Answered { age },
      _ => DevtoolsAnswerAge::Waiting,
    }
  }
}

impl GamePanelSource for GameInspectorPanel {
  fn lend_view(&mut self) -> &mut dyn DevtoolsPanel {
    self.get_view_mut()
  }

  /// Picks at the click, takes arrived answers, follows the inspected object and reads it again when due and a game
  /// runs.
  fn fill(&mut self, context: &GamePanelContext<'_>) {
    let now: Instant = context.now;

    if let Some(click) = context.click {
      self.pick_at(context, click);
    }

    self.poll_pick(context);
    self.follow(context);
    self.poll_read(now);
    self.show_hits(context.histories.map(|histories| &histories.damage));

    if let (Some(game_loop), Some(id)) = (context.game_loop, self.shown) {
      self.read.ask_if_due(
        game_loop,
        GameInspectRead {
          target: GameObjectReference::Id(id),
        },
        now,
      );
    }

    let answer: Option<DevtoolsAnswerAge> = self.shown.map(|shown| self.find_answer_age(shown, now));
    let inspector: &mut DevtoolsInspector = self.view.get_inspector_mut();

    inspector.answer = answer;

    if self.shown.is_none() {
      inspector.absent = Some(String::from(Self::NOTHING));
    }

    self.outline = self.shown.filter(|_| !self.is_gone).map(|id| GamePanelOutline {
      id,
      position: self.place,
    });
  }

  /// Drops the read, the pick, the hits and the outline, so stale answers are not shown on reopening.
  fn shut(&mut self) {
    self.read.let_go();
    self.hits_shown = None;
    self.view.get_inspector_mut().hits.clear();
    self.pick = None;
    self.outline = None;
  }

  /// Returns the outlined object, unless a read found it gone.
  fn get_outline(&self) -> Option<GamePanelOutline> {
    self.outline
  }

  /// Takes the picked object as a console line that inspects it.
  fn take_requests(&mut self) -> Vec<GamePanelRequest> {
    std::mem::take(&mut self.requests)
  }
}
