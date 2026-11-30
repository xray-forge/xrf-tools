use std::str::SplitWhitespace;
use std::sync::mpsc::{self, Receiver, Sender};

use xrf_game_console::{
  ConsoleAnswer, ConsoleArgument, ConsoleCommand, ConsolePending, ConsoleRegistry, ConsoleReply, ConsoleValue,
};

use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::screenshot::file::game_screenshot_place::GameScreenshotPlace;
use crate::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::screenshot::game_screenshot_ask::GameScreenshotAsk;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;

/// The console's screenshot, X-Ray's `screenshot`: presentation's, so it is taken while paused, from a free camera and
/// during a replay, and nothing of it is sent to the loop or recorded. The line asks play for the shot and answers once
/// the writer saved it, or why it did not; the screenshot key and the tools bar's General menu run it as lines.
pub(crate) struct GameScreenshotCommands;

impl GameScreenshotCommands {
  /// The screenshot's command.
  pub(crate) const SCREENSHOT: &'static str = "screenshot";

  /// Puts the screenshot's command into `registry`.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(
      ConsoleCommand::new(
        Self::SCREENSHOT,
        "[clean|tools]",
        "saves a screenshot to the screenshots folder: clean (the default) the world alone, tools the frame as the \
         window shows it, the developer's tools and what they draw included",
        |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::run(state, argument.unwrap_or_default()),
      )
      .with_argument(ConsoleArgument::new(
        "kind",
        GameScreenshotKind::ALL.map(|kind| ConsoleValue::new(kind.get_name(), kind.describe())),
      )),
    );
  }

  /// The line that takes a screenshot of `kind`, the clean one's being the bare command.
  pub(crate) fn create_line(kind: GameScreenshotKind) -> String {
    match kind {
      GameScreenshotKind::Clean => String::from(Self::SCREENSHOT),
      GameScreenshotKind::Tools => format!("{} {}", Self::SCREENSHOT, kind.get_name()),
    }
  }

  /// Asks play for the shot `line` names, clean where it names none, answering once it is saved; refused for a kind
  /// not listed, a word past it, or no game running yet.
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

    state.effects.push(GameConsoleEffect::Screenshot(GameScreenshotAsk {
      kind,
      place: GameScreenshotPlace::Screenshots,
      reply,
    }));

    ConsoleReply::Later(ConsolePending::new(answer, Self::describe))
  }

  /// What the console answers a shot's end with: the file saved, or why none was.
  fn describe(answer: GameScreenshotAnswer) -> ConsoleAnswer {
    match answer {
      Ok(saved) => ConsoleAnswer::succeed(saved.describe()),
      Err(reason) => ConsoleAnswer::fail(format!("No screenshot was saved: {reason}")),
    }
  }
}
