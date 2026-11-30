use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_developer::{
  DeveloperAnswerAge, DeveloperInspector, DeveloperInspectorPanel, DeveloperPanel, DeveloperViewClick,
};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;
use xrf_renderer::{RenderLevelHit, RenderPick};

use crate::console::commands::game_panel_commands::GamePanelCommands;
use crate::console::game_console_state::GameConsoleState;
use crate::developer::game_panel_ask::GamePanelAsk;
use crate::developer::game_panel_lent::GamePanelLent;
use crate::developer::game_panel_outline::GamePanelOutline;
use crate::developer::game_panel_source::GamePanelSource;
use crate::read::game_panel_read::GamePanelRead;
use crate::read::inspect::game_inspect_object::GameInspectObject;
use crate::read::inspect::game_inspect_read::GameInspectRead;
use crate::read::inspect::game_inspect_target::GameInspectTarget;

/// The game's side of the inspector: the object it shows, followed from what the console or a panel last asked to
/// inspect and read from the loop four times a second at most while open, one read in flight; and the pick of a click
/// on the view, its answer polled, never waited on, a drawn object's slot then read to the id standing in it, which is
/// inspected through the console's `inspect` so the drawer says it and every path ends in one place. While open it
/// outlines the object shown in the view, from the moment it is asked until a read finds it gone (`get_outline`).
pub(crate) struct GameInspectorPanel {
  view: DeveloperInspectorPanel,
  read: GamePanelRead<GameInspectRead>,
  /// The answer of the pick in flight, none while none is.
  pick: Option<Receiver<XrfResult<RenderPick>>>,
  /// The object shown, none before the first.
  shown: Option<ObjectId>,
  /// Where the last read of the object shown placed it, none before one came.
  place: Option<Vec3>,
  /// Whether a read of the object shown found none: the registry let it go, or never held it.
  is_gone: bool,
  /// The object outlined in the view as the panel was last filled: the one shown while it stands, none while the panel
  /// is shut.
  outline: Option<GamePanelOutline>,
  asks: Vec<GamePanelAsk>,
}

impl Default for GameInspectorPanel {
  fn default() -> Self {
    Self {
      view: DeveloperInspectorPanel::default(),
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
  /// How long after one read the next may be asked: four times a second.
  const PERIOD: Duration = Duration::from_millis(250);

  /// What the panel says before anything is inspected.
  const NOTHING: &'static str = "Nothing inspected: in tools mode (F10) or with the console open, click an object on \
     the view or a row of the A-Life panel, or enter inspect <id>";

  pub(crate) fn get_view_mut(&mut self) -> &mut DeveloperInspectorPanel {
    &mut self.view
  }

  /// Asks the lent view what it draws under `click`, where a game runs to resolve what it meets.
  fn pick_at(&mut self, lent: &GamePanelLent<'_>, click: DeveloperViewClick) {
    let inspector: &mut DeveloperInspector = self.view.get_inspector_mut();

    if lent.game_loop.is_none() {
      inspector.picked = Some(String::from(GameConsoleState::NO_GAME));

      return;
    }

    self.pick = Some(lent.pick_view.pick(click));
    inspector.picked = Some(format!("Picking at {:.0}, {:.0}", click.x, click.y));
  }

  /// Takes the answer of the pick in flight where it came: a drawn object's slot is read to the object standing in it;
  /// the level or nothing is said so.
  fn poll_pick(&mut self, lent: &GamePanelLent<'_>) {
    let Some(pick) = self.pick.as_ref() else {
      return;
    };
    let answer: Option<XrfResult<RenderPick>> = match pick.try_recv() {
      Ok(answer) => Some(answer),
      Err(TryRecvError::Empty) => return,
      Err(TryRecvError::Disconnected) => None,
    };

    self.pick = None;

    let picked: String = match answer {
      Some(Ok(RenderPick {
        hit: Some(RenderLevelHit::Spawn { object, .. }),
        ..
      })) => match lent.game_loop {
        Some(game_loop) => {
          self.read.ask(
            game_loop,
            GameInspectRead {
              target: GameInspectTarget::Slot(object),
            },
            lent.now,
          );

          format!("Picked slot {object}: reading the object standing in it")
        }
        None => String::from(GameConsoleState::NO_GAME),
      },
      // The renderer's space is the engine's mirrored through `z`; the engine's axes are what the readouts write.
      Some(Ok(RenderPick {
        hit: Some(RenderLevelHit::Surface { point, .. } | RenderLevelHit::Helper { point, .. }),
        ..
      })) => format!(
        "Picked the level at x {:.1} y {:.1} z {:.1}: no object there",
        point[0], point[1], -point[2]
      ),
      Some(Ok(RenderPick { hit: None, .. })) => String::from("Picked nothing: nothing is drawn there"),
      Some(Err(error)) => format!("The pick failed: {error}"),
      None => String::from("The pick got no answer: the renderer stopped drawing the view"),
    };

    self.view.get_inspector_mut().picked = Some(picked);
  }

  /// Follows the object last asked to inspect where it is not the one shown, asking it at once, the last pick's note
  /// let go.
  fn follow(&mut self, lent: &GamePanelLent<'_>) {
    let Some(id) = lent.inspected.filter(|id| self.shown != Some(*id)) else {
      return;
    };
    let inspector: &mut DeveloperInspector = self.view.get_inspector_mut();

    // What a pick met says nothing of an object asked from elsewhere; a pick's own object is shown before it is asked.
    self.shown = Some(id);
    self.place = None;
    self.is_gone = false;
    inspector.picked = None;
    inspector.absent = None;
    Self::show_lines(inspector, None);

    if let Some(game_loop) = lent.game_loop {
      self.read.ask(
        game_loop,
        GameInspectRead {
          target: GameInspectTarget::Id(id),
        },
        lent.now,
      );
    }
  }

  /// Takes the answer of the read in flight where it came: a picked slot's object becomes the one shown and is
  /// inspected through the console; the object shown is shown again, or said to be gone with its last lines kept.
  fn poll_read(&mut self, now: Instant) {
    if !self.read.poll(now) {
      return;
    }

    let Some(report) = self.read.get_report() else {
      return;
    };
    let inspector: &mut DeveloperInspector = self.view.get_inspector_mut();

    match (report.target, &report.object) {
      (GameInspectTarget::Slot(slot), Some(object)) => {
        inspector.picked = Some(format!("Picked {} in slot {slot}", object.id));
        inspector.absent = None;
        Self::show_lines(inspector, Some(object));
        self.shown = Some(object.id);
        self.place = Some(object.record.position);
        self.is_gone = false;
        self
          .asks
          .push(GamePanelAsk::Console(GamePanelCommands::create_inspect_line(object.id)));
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

  /// Shows `object`'s lines in `inspector`, each section's, or none.
  fn show_lines(inspector: &mut DeveloperInspector, object: Option<&GameInspectObject>) {
    inspector.object = object.map_or_else(Vec::new, GameInspectObject::describe_object);
    inspector.place = object.map_or_else(Vec::new, GameInspectObject::describe_place);
    inspector.relations = object.map_or_else(Vec::new, GameInspectObject::describe_relations);
    inspector.schedule = object.map_or_else(Vec::new, GameInspectObject::describe_schedule);
    inspector.concerns = object.map_or_else(Vec::new, GameInspectObject::describe_concerns);
  }

  /// How fresh what shows of `shown` is: waiting until a read of it came, lost once the loop stopped before answering.
  fn find_answer_age(&self, shown: ObjectId, now: Instant) -> DeveloperAnswerAge {
    if self.read.is_lost() {
      return DeveloperAnswerAge::Lost;
    }

    match (self.read.get_report(), self.read.get_age(now)) {
      (Some(report), Some(age)) if report.is_of(shown) => DeveloperAnswerAge::Answered { age },
      _ => DeveloperAnswerAge::Waiting,
    }
  }
}

impl GamePanelSource for GameInspectorPanel {
  fn lend_view(&mut self) -> &mut dyn DeveloperPanel {
    self.get_view_mut()
  }

  /// Fills the panel at the lent clock: picks at the lent click, takes the pick's answer and the read's where they
  /// came, follows the object asked to inspect, asks the object shown again once due, none while no game runs, and
  /// tells how fresh what it shows is.
  fn fill(&mut self, lent: &GamePanelLent<'_>) {
    let now: Instant = lent.now;

    if let Some(click) = lent.click {
      self.pick_at(lent, click);
    }

    self.poll_pick(lent);
    self.follow(lent);
    self.poll_read(now);

    if let (Some(game_loop), Some(id)) = (lent.game_loop, self.shown) {
      self.read.ask_if_due(
        game_loop,
        GameInspectRead {
          target: GameInspectTarget::Id(id),
        },
        now,
      );
    }

    let answer: Option<DeveloperAnswerAge> = self.shown.map(|shown| self.find_answer_age(shown, now));
    let inspector: &mut DeveloperInspector = self.view.get_inspector_mut();

    inspector.answer = answer;

    if self.shown.is_none() {
      inspector.absent = Some(String::from(Self::NOTHING));
    }

    self.outline = self.shown.filter(|_| !self.is_gone).map(|id| GamePanelOutline {
      id,
      position: self.place,
    });
  }

  /// Lets go of the read and the pick in flight while the panel is shut, so neither is taken as just come once it
  /// opens again, and of the outline.
  fn shut(&mut self) {
    self.read.let_go();
    self.pick = None;
    self.outline = None;
  }

  /// The object shown from the moment it is asked, before its first read places it, until a read finds it gone.
  fn get_outline(&self) -> Option<GamePanelOutline> {
    self.outline
  }

  /// The object a pick met, as the console line that inspects it.
  fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    std::mem::take(&mut self.asks)
  }
}
