use std::convert;
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_console::Pending;
use xrf_game_devtools::{DevtoolsAnswerAge, DevtoolsInspector, DevtoolsInspectorPanel, DevtoolsPanel};
use xrf_game_objects::ObjectId;
use xrf_game_overlay::OverlayViewClick;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderLevelHit, RenderPick};

use crate::console::game_console_state::GameConsoleState;
use crate::read::game_panel_read::GamePanelRead;
use crate::read::inspect::game_inspect_object::GameInspectObject;
use crate::read::inspect::game_inspect_read::GameInspectRead;
use crate::read::inspect::game_inspect_target::GameInspectTarget;
use crate::tools::devtools::commands::game_inspect_command::GameInspectCommand;
use crate::tools::devtools::game_panel_ask::GamePanelAsk;
use crate::tools::devtools::game_panel_context::GamePanelContext;
use crate::tools::devtools::game_panel_outline::GamePanelOutline;
use crate::tools::devtools::game_panel_source::GamePanelSource;

/// Game side of the inspector: follows the last object asked for, reading it from the loop at most four times a second
/// while open, one read in flight. A view click is picked asynchronously, and the drawn slot resolved to an object id
/// is inspected through the console's `inspect`, so every path ends in one place. While open it outlines the object
/// from the ask until a read finds it gone (`get_outline`).
pub(crate) struct GameInspectorPanel {
  view: DevtoolsInspectorPanel,
  read: GamePanelRead<GameInspectRead>,
  /// Pick in flight.
  pick: Option<Pending<XrfResult<RenderPick>>>,
  /// Object shown; `None` before the first.
  shown: Option<ObjectId>,
  /// Position from the last read; `None` before one came.
  place: Option<Vec3>,
  /// Whether a read found the object missing from the registry.
  is_gone: bool,
  /// Object outlined at the last fill; `None` while shut.
  outline: Option<GamePanelOutline>,
  asks: Vec<GamePanelAsk>,
}

impl Default for GameInspectorPanel {
  fn default() -> Self {
    Self {
      view: DevtoolsInspectorPanel::default(),
      read: GamePanelRead::every(Self::PERIOD),
      pick: None,
      shown: None,
      place: None,
      is_gone: false,
      outline: None,
      asks: Vec::new(),
    }
  }
}

impl GameInspectorPanel {
  /// Minimum gap between reads: four a second.
  const PERIOD: Duration = Duration::from_millis(250);

  /// Message before anything is inspected.
  const NOTHING: &'static str = "Nothing inspected: in tools mode (F10) or with the console open, click an object on \
     the view or a row of the A-Life panel, or enter inspect <id>";

  pub(crate) fn get_view_mut(&mut self) -> &mut DevtoolsInspectorPanel {
    &mut self.view
  }

  /// Asks the view what it draws under `click`, when a game runs to resolve it.
  fn pick_at(&mut self, context: &GamePanelContext<'_>, click: OverlayViewClick) {
    let inspector: &mut DevtoolsInspector = self.view.get_inspector_mut();

    if context.game_loop.is_none() {
      inspector.picked = Some(String::from(GameConsoleState::NO_GAME));

      return;
    }

    self.pick = Some(Pending::new(
      context.pick_view.pick(click),
      convert::identity,
      "The pick got no answer: the renderer stopped drawing the view",
    ));
    inspector.picked = Some(format!("Picking at {:.0}, {:.0}", click.x, click.y));
  }

  /// Takes an arrived pick: a drawn object's slot is resolved to its object; the level or nothing is reported as such.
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
              target: GameInspectTarget::Slot(object),
            },
            context.now,
          );

          format!("Picked slot {object}: reading the object standing in it")
        }
        None => String::from(GameConsoleState::NO_GAME),
      },
      // The renderer's space is the engine's mirrored through `z`; the engine's axes are what the readouts write.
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

  /// Switches to the object last asked for when it differs from the shown one, reading it at once and dropping the pick
  /// note.
  fn follow(&mut self, context: &GamePanelContext<'_>) {
    let Some(id) = context.inspected.filter(|id| self.shown != Some(*id)) else {
      return;
    };
    let inspector: &mut DevtoolsInspector = self.view.get_inspector_mut();

    // What a pick met says nothing of an object asked from elsewhere; a pick's own object is shown before it is asked.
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
          target: GameInspectTarget::Id(id),
        },
        context.now,
      );
    }
  }

  /// Takes an arrived read: a picked slot's object becomes shown and is inspected through the console; the shown object
  /// is refreshed, or marked gone with its last lines kept.
  fn poll_read(&mut self, now: Instant) {
    if !self.read.poll(now) {
      return;
    }

    let Some(report) = self.read.get_report() else {
      return;
    };
    let inspector: &mut DevtoolsInspector = self.view.get_inspector_mut();

    match (report.target, &report.object) {
      (GameInspectTarget::Slot(slot), Some(object)) => {
        inspector.picked = Some(format!("Picked {} in slot {slot}", object.id));
        inspector.absent = None;
        Self::show_lines(inspector, Some(object));
        self.shown = Some(object.id);
        self.place = Some(object.record.position);
        self.is_gone = false;
        match GameInspectCommand::create_object_line(object.id) {
          Ok(line) => self.asks.push(GamePanelAsk::Console(line)),
          Err(refusal) => log::error!("The picked object's inspect line is refused: {refusal}"),
        }
      }
      (GameInspectTarget::Slot(_), None) => inspector.picked = Some(report.describe_absent()),
      (GameInspectTarget::Id(id), object) if self.shown == Some(id) => {
        self.place = object.as_ref().map(|object| object.record.position);
        self.is_gone = object.is_none();

        if let Some(object) = object {
          inspector.absent = None;
          Self::show_lines(inspector, Some(object));
        } else if inspector.object.is_empty() {
          inspector.absent = Some(report.describe_absent());
        } else {
          inspector.absent = Some(format!("Gone: the registry let id {id} go; its last read shows below"));
        }
      }
      (GameInspectTarget::Id(_), _) => {}
    }
  }

  /// Shows `object`'s section lines in `inspector`, or none.
  fn show_lines(inspector: &mut DevtoolsInspector, object: Option<&GameInspectObject>) {
    inspector.object = object.map_or_else(Vec::new, GameInspectObject::describe_object);
    inspector.place = object.map_or_else(Vec::new, GameInspectObject::describe_place);
    inspector.relations = object.map_or_else(Vec::new, GameInspectObject::describe_relations);
    inspector.schedule = object.map_or_else(Vec::new, GameInspectObject::describe_schedule);
    inspector.concerns = object.map_or_else(Vec::new, GameInspectObject::describe_concerns);
    inspector.health = object.map_or_else(Vec::new, GameInspectObject::describe_health);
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

  /// Fills the panel: picks at the lent click, takes arrived answers, follows the asked object, reads it again when due
  /// (not without a game), and shows the data's age.
  fn fill(&mut self, context: &GamePanelContext<'_>) {
    let now: Instant = context.now;

    if let Some(click) = context.click {
      self.pick_at(context, click);
    }

    self.poll_pick(context);
    self.follow(context);
    self.poll_read(now);

    if let (Some(game_loop), Some(id)) = (context.game_loop, self.shown) {
      self.read.ask_if_due(
        game_loop,
        GameInspectRead {
          target: GameInspectTarget::Id(id),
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

  /// Drops the read, pick and outline while shut, so stale answers are not taken on reopening.
  fn shut(&mut self) {
    self.read.let_go();
    self.pick = None;
    self.outline = None;
  }

  /// Returns the outlined object, from the ask until a read finds it gone.
  fn get_outline(&self) -> Option<GamePanelOutline> {
    self.outline
  }

  /// Takes the picked object as a console line inspecting it.
  fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    std::mem::take(&mut self.asks)
  }
}
