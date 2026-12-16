use std::time::Duration;

use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_presentation::GameSoundReading;
use xrf_game_server::GameServerLine;

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;
use crate::devtools::game_audio_panel::GameAudioPanel;

/// What `sound` takes: how many voices to list.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameControlSoundArguments {
  /// Voices listed, the loudest first, 50 unless given
  #[argument(max = GameControlSoundRead::MOST_VOICES)]
  pub(crate) voices: Option<usize>,
}

/// `sound`: the level's sound as the audio panel shows it. It is read at most once a period, a read inside it
/// answered by the last with its age, so looping agents cost at most four audio control ticks a second.
pub(crate) struct GameControlSoundRead;

impl GameControlSoundRead {
  /// Minimum gap between sound reads: four a second, as the audio panel reads.
  pub(crate) const PERIOD: Duration = Duration::from_millis(250);

  /// Most voices a read lists, four times the panel's.
  pub(crate) const MOST_VOICES: usize = 4 * GameAudioPanel::VOICES;
}

impl CommandDeclaration for GameControlSoundRead {
  const NAME: &'static str = "sound";
  const ABOUT: &'static str = "the listener, voices, music, mixer and acoustics, read at most four times a second \
    (`ageMs`)";

  type Availability = Release;
  type Arguments = GameControlSoundArguments;
}

impl GameReadDeclaration for GameControlSoundRead {
  fn run(line: &mut GameReadLine<'_>, arguments: GameControlSoundArguments) -> GameReadReply {
    let GameReadLine { context, sound, .. } = line;
    let Some(audio) = context.audio else {
      return GameReadReply::Now(Err(String::from(GameServerLine::NO_GAME)));
    };

    sound.read_if_due(context.sound_view, audio, context.now);

    GameReadReply::Now(GameReadReply::encode(&GameSoundReading::of(
      sound.get_heard(),
      sound.get_age(context.now).unwrap_or_default(),
      arguments.voices.unwrap_or(GameAudioPanel::VOICES),
    )))
  }
}
