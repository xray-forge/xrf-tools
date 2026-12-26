use xrf_game_command::{CommandDeclaration, CommandNoArguments, Release};
use xrf_game_server::GameServerLine;

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;
use crate::read::weather::game_weather_reading::GameWeatherReading;
use crate::read::weather::game_weather_shown::GameWeatherShown;

/// `weather`: the weather as its panel shows it.
pub(crate) struct GameControlWeatherRead;

impl CommandDeclaration for GameControlWeatherRead {
  const NAME: &'static str = "weather";
  const ABOUT: &'static str = "cycle, effect and current mix. The mix keeps the keyframes' names, which carry no unit \
    (`fog_distance`, `wind_speed`)";

  type Availability = Release;
  type Arguments = CommandNoArguments;
}

impl GameReadDeclaration for GameControlWeatherRead {
  fn run(line: &mut GameReadLine<'_>, _: CommandNoArguments) -> GameReadReply {
    GameReadReply::Now(match line.context.weather {
      Some(weather) => GameReadReply::encode(&GameWeatherReading::of(&GameWeatherShown::read(line.context), weather)),
      None => Err(String::from(GameServerLine::NO_GAME)),
    })
  }
}
