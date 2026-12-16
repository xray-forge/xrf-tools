use std::sync::mpsc::{self, Receiver, Sender};

use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, CommandRefusal, Release};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_server::GameServerLine;

use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::screenshot::game_screenshot_ask::GameScreenshotAsk;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::screenshot::game_screenshot_place::GameScreenshotPlace;

/// What `screenshot` takes: what the picture holds, clean unless given.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct GameScreenshotArguments {
  /// The world alone (clean) or the frame as the window shows it (tools); clean unless given
  #[argument(choice, usage = "[clean|tools]")]
  pub(crate) kind: Option<GameScreenshotKind>,
}

/// `screenshot [clean|tools]`, as in X-Ray: asks play for a shot, answering once the file is saved. It belongs to
/// presentation, so it works in every run, while paused, from a free camera and during replays, and is never recorded;
/// refused with no running game, and by play where the game is assembled without a taker (`GameScreenshotAsk::take`).
/// The screenshot key and the tools' General menu run it as lines.
pub struct GameScreenshotCommand;

impl GameScreenshotCommand {
  /// The line taking a `kind` screenshot, one every run holds.
  ///
  /// # Errors
  ///
  /// Refuses what its declaration refuses, which no kind is.
  pub fn create_kind_line(kind: GameScreenshotKind) -> Result<String, CommandRefusal> {
    Self::create_release_line(&GameScreenshotArguments { kind: Some(kind) })
  }

  /// Describes a finished shot: the saved file or why none was saved.
  fn describe(answer: GameScreenshotAnswer) -> ConsoleAnswer {
    match answer {
      Ok(saved) => ConsoleAnswer::succeed(saved.describe()),
      Err(reason) => ConsoleAnswer::fail(format!("No screenshot was saved: {reason}")),
    }
  }
}

impl CommandDeclaration for GameScreenshotCommand {
  const NAME: &'static str = "screenshot";
  const ABOUT: &'static str = "saves a screenshot to the screenshots directory: clean (the default) the world alone, \
    tools the frame as the window shows it, the developer's tools and what they draw included";

  type Availability = Release;
  type Arguments = GameScreenshotArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameScreenshotCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameScreenshotArguments) -> ConsoleReply {
    if state.game.is_none() {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameServerLine::NO_GAME));
    }

    let (reply, answer): (Sender<GameScreenshotAnswer>, Receiver<GameScreenshotAnswer>) = mpsc::channel();

    state
      .effects
      .push(GameConsoleEffect::Deferred(Box::new(GameScreenshotAsk {
        kind: arguments.kind.unwrap_or_default(),
        place: GameScreenshotPlace::Screenshots,
        reply,
      })));

    ConsoleReply::later(answer, Self::describe)
  }
}
