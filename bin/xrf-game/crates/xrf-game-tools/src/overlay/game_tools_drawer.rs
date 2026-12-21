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

/// The tools' console drawer and panel windows (`DevtoolsLayer`) on the game's host: the tools' keys, read before
/// anything else takes input, the drawer they open, the lines and log records it shows and the lines typed into it.
/// The drawer is the one hold it owns; nothing here keeps a copy of where the game stands.
#[derive(Default)]
pub(crate) struct GameToolsDrawer {
  layer: DevtoolsLayer,
}

impl GameToolsDrawer {
  /// The host set up for the tools: as many passes as the panels ask, the console key's own character never typed.
  pub(crate) const SETUP: OverlaySetup = OverlaySetup {
    passes: DevtoolsPanels::PASSES,
    ignored_text: DevtoolsKeys::CONSOLE_TEXT,
  };

  /// Target of the dropped-records warning.
  const DROPPED_TARGET: &'static str = "xrf_logging";

  /// Returns whether the drawer is open.
  pub(crate) fn is_open(&self) -> bool {
    self.layer.is_open()
  }

  /// Returns `holds`, the game's, with the drawer as it stands here.
  pub(crate) fn hold(&self, holds: OverlayHolds) -> OverlayHolds {
    OverlayHolds {
      is_drawer: self.layer.is_open(),
      ..holds
    }
  }

  /// Reads the tools' keys from `event` whatever holds: the console key opens or shuts the drawer at once, the tools
  /// key asks its switch, and a repeat or release of either is kept from the game.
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

  /// Opens or shuts the drawer; shut, the keyboard goes back to the console's line, taken from any panel field.
  pub(crate) fn set_open(&mut self, is_open: bool, host: &mut OverlayHost) {
    self.layer.set_open(is_open);

    if !is_open {
      host.stop_text_input();
    }
  }

  /// Goes one step back as Escape asks: the console's suggestions are hidden first, then the drawer shuts.
  pub(crate) fn step_back(&mut self, host: &mut OverlayHost) {
    if !self.layer.get_console_mut().dismiss() {
      self.set_open(false, host);
    }
  }

  /// Adds `shown`, the lines answered since the last draw, then the records `log` took since, at the bottom of the
  /// console, returning whether any was added. The tail keeps info and up whatever the filter shows, so a filter raised
  /// and lowered again loses nothing, and debug records only while the filter is lowered to them.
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

  /// Runs the lines entered into the drawer in `context`, in the order entered, then completes the line asked
  /// completed and suggests from the line it left or the one typed, returning whether the drawer changed.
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

    // After a completion, so the line it left is suggested from at once.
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

  /// Returns the console's shown rows as drawn (`DevtoolsLog::format_shown`), what a copy with nothing selected
  /// copies; `None` while none show, leaving the clipboard as it was.
  pub(crate) fn format_shown(&self) -> Option<String> {
    Some(self.layer.get_console().get_log().format_shown()).filter(|text| !text.is_empty())
  }

  /// Lends the drawer and the panels' windows to a build with no readouts, panels or menu bar (`DevtoolsBuild::of`),
  /// for the build to add what it shows.
  pub(crate) fn lend(&mut self) -> DevtoolsBuild<'_> {
    DevtoolsBuild::of(&mut self.layer)
  }

  /// Returns the tools' console and panels.
  pub(crate) fn get_layer_mut(&mut self) -> &mut DevtoolsLayer {
    &mut self.layer
  }

  /// Creates drawer entries for an answered line: the echo, tagged with who ran it, then each answer line.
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

  /// Creates drawer entries for taken log records, preceded by a dropped-count warning when any were dropped.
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
