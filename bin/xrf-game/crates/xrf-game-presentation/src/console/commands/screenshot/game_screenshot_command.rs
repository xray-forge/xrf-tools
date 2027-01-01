use std::sync::mpsc::{self, Receiver, Sender};

use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArgumentError, CommandArguments, CommandDeclaration, Release};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_server::GameServerLine;

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::screenshot::game_screenshot_place::GameScreenshotPlace;
use crate::screenshot::game_screenshot_request::GameScreenshotRequest;

/// Arguments of `screenshot`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct GameScreenshotArguments {
  /// Contents of the screenshot: only the world (clean) or the whole window (tools); clean by default
  #[argument(choice, usage = "[clean|tools]")]
  pub(crate) kind: Option<GameScreenshotKind>,
}

/// `screenshot [clean|tools]`, as in X-Ray: requests a screenshot and answers once the file is saved.
///
/// It is never recorded and works in every run, while paused, from a free camera and during replays. It is refused
/// without a running game or a screenshot taker (`GameScreenshotRequest::take`). The screenshot key and the tools'
/// General menu run it as lines.
pub struct GameScreenshotCommand;

impl GameScreenshotCommand {
  /// Creates the line that takes a `kind` screenshot, which every run accepts.
  ///
  /// # Errors
  ///
  /// Returns a refusal when the command's declaration rejects the kind, which no kind causes.
  pub fn create_kind_line(kind: GameScreenshotKind) -> Result<String, CommandArgumentError> {
    Self::create_release_line(&GameScreenshotArguments { kind: Some(kind) })
  }

  /// Describes a finished screenshot by its saved file, or by the reason none was saved.
  fn describe(answer: GameScreenshotAnswer) -> ConsoleAnswer {
    match answer {
      Ok(saved) => ConsoleAnswer::succeed(saved.describe()),
      Err(reason) => ConsoleAnswer::fail(format!("No screenshot was saved: {reason}")),
    }
  }
}

impl CommandDeclaration for GameScreenshotCommand {
  const NAME: &'static str = "screenshot";
  const ABOUT: &'static str = "saves a screenshot to the screenshots directory. By default it is clean: only the \
    world. With tools, it shows the whole window, including the developer tools and what they draw";

  type Availability = Release;
  type Arguments = GameScreenshotArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameScreenshotCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameScreenshotArguments) -> ConsoleReply {
    if state.game.is_none() {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameServerLine::NO_GAME));
    }

    let (reply, answer): (Sender<GameScreenshotAnswer>, Receiver<GameScreenshotAnswer>) = mpsc::channel();

    state.screenshots.push(GameScreenshotRequest {
      kind: arguments.kind.unwrap_or_default(),
      place: GameScreenshotPlace::Screenshots,
      reply,
    });

    ConsoleReply::later(answer, Self::describe)
  }
}
