use std::str::SplitWhitespace;
use std::sync::mpsc::{self, Receiver, Sender};

use xrf_game_console::{ConsoleAnswer, ConsoleArgument, ConsoleCommand, ConsoleRegistry, ConsoleReply, ConsoleValue};

use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::tools::screenshot::file::game_screenshot_place::GameScreenshotPlace;
use crate::tools::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::tools::screenshot::game_screenshot_ask::GameScreenshotAsk;
use crate::tools::screenshot::game_screenshot_kind::GameScreenshotKind;

/// Console `screenshot`, as in X-Ray. It belongs to presentation, so it works while paused, from a free camera and
/// during replays, and is never recorded. It answers once the file is saved; the screenshot key and General menu run it
/// as lines.
pub(crate) struct GameScreenshotCommands;

impl GameScreenshotCommands {
  /// Screenshot command.
  pub(crate) const SCREENSHOT: &'static str = "screenshot";

  /// Registers the screenshot command.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(
      ConsoleCommand::new(
        Self::SCREENSHOT,
        "[clean|tools]",
        "saves a screenshot to the screenshots directory: clean (the default) the world alone, tools the frame as the \
         window shows it, the developer's tools and what they draw included",
        |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::run(state, argument.unwrap_or_default()),
      )
      .with_argument(ConsoleArgument::new(
        "kind",
        GameScreenshotKind::ALL.map(|kind| ConsoleValue::new(kind.get_name(), kind.describe())),
      )),
    );
  }

  /// Creates the line that takes a `kind` screenshot; clean is the bare command.
  pub(crate) fn create_line(kind: GameScreenshotKind) -> String {
    match kind {
      GameScreenshotKind::Clean => String::from(Self::SCREENSHOT),
      GameScreenshotKind::Tools => format!("{} {}", Self::SCREENSHOT, kind.get_name()),
    }
  }

  /// Asks play for the shot `line` names, clean by default, answering once saved. Refuses unknown kinds, extra words,
  /// or no running game; a game assembled without the writer refuses it once play takes the ask
  /// (`GameScreenshotAsk::take`).
  fn run(state: &mut GameConsoleState<'_>, line: &str) -> ConsoleReply {
    let mut words: SplitWhitespace<'_> = line.split_whitespace();
    let kind: GameScreenshotKind = match words.next() {
      None => GameScreenshotKind::Clean,
      Some(name) => match GameScreenshotKind::of_name(name) {
        Some(kind) => kind,
        None => {
          return ConsoleReply::Now(ConsoleAnswer::fail(format!(
            "No screenshot is named '{name}': take clean or tools"
          )));
        }
      },
    };

    if let Some(extra) = words.next() {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{extra}' is past what screenshot takes: clean or tools"
      )));
    }

    if state.game.is_none() {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameConsoleState::NO_GAME));
    }

    let (reply, answer): (Sender<GameScreenshotAnswer>, Receiver<GameScreenshotAnswer>) = mpsc::channel();

    state
      .effects
      .push(GameConsoleEffect::Deferred(Box::new(GameScreenshotAsk {
        kind,
        place: GameScreenshotPlace::Screenshots,
        reply,
      })));

    ConsoleReply::later(answer, Self::describe)
  }

  /// Describes a finished shot: the saved file or why none was saved.
  fn describe(answer: GameScreenshotAnswer) -> ConsoleAnswer {
    match answer {
      Ok(saved) => ConsoleAnswer::succeed(saved.describe()),
      Err(reason) => ConsoleAnswer::fail(format!("No screenshot was saved: {reason}")),
    }
  }
}
