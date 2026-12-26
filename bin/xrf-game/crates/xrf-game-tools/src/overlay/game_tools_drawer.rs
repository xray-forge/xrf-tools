use log::Level;
use xrf_game_console::{ConsoleChoice, ConsoleCompletion};
use xrf_game_devtools::{
  DevtoolsBuild, DevtoolsConsole, DevtoolsEntry, DevtoolsEntryKind, DevtoolsKey, DevtoolsKeys, DevtoolsLayer,
  DevtoolsPanels, DevtoolsSuggestion,
};
use xrf_game_overlay::{OverlayHolds, OverlayHost, OverlaySetup};
use xrf_game_platform::PlatformEvent;
use xrf_game_presentation::{GameConsoleShown, GameConsoleSource, GameLayerContext};
use xrf_logging::{LogEntry, LogTail, LogTaken};

use crate::overlay::game_tools_taken::GameToolsTaken;

/// Console drawer and panel windows (`DevtoolsLayer`) on the game's overlay host, with the tools' keys.
///
/// The keys are read before anything else takes input. The drawer is the only input hold this type owns.
#[derive(Default)]
pub(crate) struct GameToolsDrawer {
  layer: DevtoolsLayer,
}

impl GameToolsDrawer {
  /// Host setup for the tools: the passes the panels need, and the console key's character ignored as text.
  pub(crate) const SETUP: OverlaySetup = OverlaySetup {
    passes: DevtoolsPanels::PASSES,
    ignored_text: DevtoolsKeys::CONSOLE_TEXT,
  };

  /// Log target of the dropped-records warning.
  const DROPPED_TARGET: &'static str = "xrf_logging";

  /// Returns whether the drawer is open.
  pub(crate) fn is_open(&self) -> bool {
    self.layer.is_open()
  }

  /// Returns the game's `holds` with the drawer's open state set.
  pub(crate) fn hold(&self, holds: OverlayHolds) -> OverlayHolds {
    OverlayHolds {
      is_drawer: self.layer.is_open(),
      ..holds
    }
  }

  /// Handles the tools' keys regardless of input holds.
  ///
  /// The console key opens or shuts the drawer at once, and the tools key requests the mode switch. Repeats and
  /// releases of both are kept from the game.
  pub(crate) fn take_key(&mut self, event: &PlatformEvent, host: &mut OverlayHost) -> GameToolsTaken {
    if !DevtoolsKeys::is_own(event) {
      return GameToolsTaken::Passed;
    }

    match DevtoolsKeys::find_press(event) {
      Some(DevtoolsKey::Console) => {
        self.set_open(!self.layer.is_open(), host);

        GameToolsTaken::Kept
      }
      Some(DevtoolsKey::Tools) => GameToolsTaken::ToolsAsked,
      None => GameToolsTaken::Kept,
    }
  }

  /// Opens or shuts the drawer; shutting it takes the keyboard from any text field.
  pub(crate) fn set_open(&mut self, is_open: bool, host: &mut OverlayHost) {
    self.layer.set_open(is_open);

    if !is_open {
      host.stop_text_input();
    }
  }

  /// Hides the console's suggestions, or shuts the drawer when there are none.
  pub(crate) fn step_back(&mut self, host: &mut OverlayHost) {
    if !self.layer.get_console_mut().dismiss() {
      self.set_open(false, host);
    }
  }

  /// Appends the answered lines `shown` and the new records of `log` to the console, returning whether any was added.
  ///
  /// The tail always keeps records from info up, so raising and lowering the filter loses nothing. It keeps debug
  /// records only while the filter shows them.
  pub(crate) fn show(&mut self, shown: Vec<GameConsoleShown>, log: &LogTail) -> bool {
    log.set_level(self.layer.get_console().get_log().get_filter().get_kept_level());

    let console: &mut DevtoolsConsole = self.layer.get_console_mut();
    let mut is_added: bool = false;

    for entry in shown
      .into_iter()
      .flat_map(Self::create_line_entries)
      .chain(Self::create_log_entries(log.take()))
    {
      console.push(entry);
      is_added = true;
    }

    is_added
  }

  /// Runs the lines entered into the drawer, applies a requested completion and updates suggestions, returning whether
  /// the drawer changed.
  pub(crate) fn take_lines(&mut self, context: &mut GameLayerContext<'_>) -> bool {
    let console: &mut DevtoolsConsole = self.layer.get_console_mut();
    let mut is_changed: bool = false;

    for line in console.take_entered() {
      context.run_console(&line, GameConsoleSource::Drawer);
    }

    if let Some(line) = console.take_completing() {
      console.complete(context.complete_console(&line).line);
      is_changed = true;
    }

    // After a completion, so suggestions match the line it left.
    if let Some(line) = console.take_typed() {
      let ConsoleCompletion { choices, .. } = context.complete_console(&line);

      console.suggest(
        choices
          .into_iter()
          .map(|ConsoleChoice { name, hint, line }| DevtoolsSuggestion { text: name, hint, line })
          .collect(),
      );
      is_changed = true;
    }

    is_changed
  }

  /// Returns the console's shown rows as text, for a copy with nothing selected.
  ///
  /// Returns `None` when no rows show, which leaves the clipboard unchanged.
  pub(crate) fn format_shown(&self) -> Option<String> {
    Some(self.layer.get_console().get_log().format_shown()).filter(|text| !text.is_empty())
  }

  /// Returns a build with the drawer and the panels' windows (`DevtoolsBuild::of`), to which the caller adds its
  /// content.
  pub(crate) fn lend(&mut self) -> DevtoolsBuild<'_> {
    DevtoolsBuild::of(&mut self.layer)
  }

  /// Returns the layer of the tools' console and panels.
  pub(crate) fn get_layer_mut(&mut self) -> &mut DevtoolsLayer {
    &mut self.layer
  }

  /// Creates the drawer entries of an answered line: its echo, tagged with the source, then the answer's lines.
  fn create_line_entries(shown: GameConsoleShown) -> impl Iterator<Item = DevtoolsEntry> {
    let GameConsoleShown { text, source, answer } = shown;
    let kind: DevtoolsEntryKind = if answer.is_failed {
      DevtoolsEntryKind::Failure
    } else {
      DevtoolsEntryKind::Answer
    };

    std::iter::once(DevtoolsEntry {
      kind: DevtoolsEntryKind::Echo {
        by: source.get_tag().map(str::to_owned),
      },
      text,
    })
    .chain(answer.lines.into_iter().map(move |text| DevtoolsEntry {
      kind: kind.clone(),
      text,
    }))
  }

  /// Creates the drawer entries of taken log records, after a warning with the count of dropped ones, if any.
  fn create_log_entries(taken: LogTaken) -> impl Iterator<Item = DevtoolsEntry> {
    let LogTaken { entries, dropped } = taken;
    let dropped: Option<DevtoolsEntry> = (dropped > 0).then(|| DevtoolsEntry {
      kind: DevtoolsEntryKind::Log {
        level: Level::Warn,
        target: String::from(Self::DROPPED_TARGET),
      },
      text: format!(
        "{dropped} log records came faster than the console takes them and were let go; the log file holds every one"
      ),
    });

    dropped.into_iter().chain(
      entries
        .into_iter()
        .map(|LogEntry { level, target, message }| DevtoolsEntry {
          kind: DevtoolsEntryKind::Log { level, target },
          text: message,
        }),
    )
  }
}
