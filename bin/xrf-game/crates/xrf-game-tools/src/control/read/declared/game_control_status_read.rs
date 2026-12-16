use xrf_game_command::{CommandDeclaration, CommandNoArguments, Release};
use xrf_game_server::GameStatusRead;

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;
use crate::read::status::game_status_flow_reading::GameStatusFlowReading;
use crate::read::status::game_status_reading::GameStatusReading;
use crate::read::status::game_status_shown::GameStatusShown;

/// `status`: the loop's state with what presentation shows beside it (`GameStatusShown`), or with no game loop where
/// play stands alone (`GameStatusFlowReading`).
pub(crate) struct GameControlStatusRead;

impl CommandDeclaration for GameControlStatusRead {
  const NAME: &'static str = "status";
  const ABOUT: &'static str = "where the game stands: its flow (`menu`, `loading` or `playing`), tick, time, cameras, \
    pace, movement, what is drawn, tools, recording, memory and what its loop and main thread cost; with no game loop, \
    only its flow, menu, window and run fields. `simState.kind` is `running`, `paused` or `stepping`; `view` `actor` \
    or `free`; `stance` `standing`, `crouching` or `crouchingLow`; `gait` `walk`, `run`, `sprint` or `crouch`. \
    `camera` is the actor's even while a free camera flies, whose own is `freeCamera`. `meanUs` and `worstUs` cover \
    the last whole second timed; `tick` leaves out its sleep, `iteration` its wait for events";

  type Availability = Release;
  type Arguments = CommandNoArguments;
}

impl GameReadDeclaration for GameControlStatusRead {
  fn run(line: &mut GameReadLine<'_>, _: CommandNoArguments) -> GameReadReply {
    let shown: GameStatusShown = (line.show)();

    // With no loop to read, where play stands is all there is to tell: the menu, or a game still opening.
    if line.context.game_loop.is_none() {
      return GameReadReply::Now(GameReadReply::encode(&GameStatusFlowReading::of(
        &shown.presentation_status,
      )));
    }

    line.ask(GameStatusRead, move |status| {
      GameStatusReading::of(&status, &shown)
        .ok_or_else(|| String::from(GameReadLine::NO_LOOP))
        .and_then(|reading| GameReadReply::encode(&reading))
    })
  }
}
