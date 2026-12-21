use xrf_game_command::{CommandDeclaration, CommandExposure, CommandKind, CommandNoArguments};
use xrf_game_server::fixtures::fixture_server::read_back;

use crate::console::commands::camera::game_camera_free_command::{GameCameraFreeArguments, GameCameraFreeCommand};
use crate::console::commands::camera::game_camera_goto_command::{GameCameraGotoArguments, GameCameraGotoCommand};
use crate::console::commands::camera::game_camera_pose_command::{GameCameraPoseArguments, GameCameraPoseCommand};
use crate::console::commands::hud::game_hud_command::{GameHudArguments, GameHudCommand};
use crate::console::commands::input::game_window_input_command::{GameWindowInputArguments, GameWindowInputCommand};
use crate::console::commands::menu::game_menu_command::{GameMenuArguments, GameMenuCommand};
use crate::console::commands::music::game_music_command::GameMusicCommand;
use crate::console::commands::music::game_music_list_command::GameMusicListCommand;
use crate::console::commands::music::game_music_set_command::{GameMusicSetArguments, GameMusicSetCommand};
use crate::console::commands::screenshot::game_screenshot_command::{GameScreenshotArguments, GameScreenshotCommand};
use crate::console::commands::settings::game_bind_command::{GameBindArguments, GameBindCommand};
use crate::console::commands::settings::game_settings_list_command::{
  GameSettingsListArguments, GameSettingsListCommand,
};
use crate::console::commands::settings::game_settings_save_command::GameSettingsSaveCommand;
use crate::console::commands::weather::game_weather_command::GameWeatherCommand;
use crate::console::commands::weather::game_weather_fx_command::{GameWeatherFxArguments, GameWeatherFxCommand};
use crate::console::commands::weather::game_weather_list_command::{GameWeatherListArguments, GameWeatherListCommand};
use crate::console::commands::weather::game_weather_set_command::{GameWeatherSetArguments, GameWeatherSetCommand};
use crate::hud::game_hud_part::GameHudPart;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::tests::fixtures::console;

#[test]
fn reads_every_presentation_commands_built_line_back_to_its_arguments() {
  for switch in [Some(true), Some(false), None] {
    read_back::<GameMenuCommand>(&GameMenuArguments { switch });
    read_back::<GameCameraFreeCommand>(&GameCameraFreeArguments { switch });
    read_back::<GameWindowInputCommand>(&GameWindowInputArguments { switch });
  }

  for part in GameHudPart::ALL.map(Some).into_iter().chain([None]) {
    for switch in [Some(true), Some(false), None] {
      read_back::<GameHudCommand>(&GameHudArguments { part, switch });
    }
  }

  for kind in GameScreenshotKind::ALL.map(Some).into_iter().chain([None]) {
    read_back::<GameScreenshotCommand>(&GameScreenshotArguments { kind });
  }

  for id in [0, 12, CommandKind::MOST_WHOLE.unsigned_abs()] {
    read_back::<GameCameraGotoCommand>(&GameCameraGotoArguments { id });
  }

  let far: f32 = GameCameraPoseCommand::MOST_COORDINATE;

  for (position, target) in [([1.0, 2.5, -3.0], None), ([-far, 0.0, far], Some([4.0, 5.0, 6.0]))] {
    for (free, fade) in [(false, false), (true, false), (false, true), (true, true)] {
      read_back::<GameCameraPoseCommand>(&GameCameraPoseArguments {
        position,
        target,
        free,
        fade,
      });
    }
  }

  for part in [Some("view.shadows."), None] {
    read_back::<GameSettingsListCommand>(&GameSettingsListArguments {
      part: part.map(String::from),
    });
  }

  for (key, second) in [
    (Some("kW"), true),
    (Some("none"), true),
    (Some("Up"), false),
    (None, false),
  ] {
    read_back::<GameBindCommand>(&GameBindArguments {
      action: String::from("forward"),
      key: key.map(String::from),
      second,
    });
  }

  for all in [true, false] {
    read_back::<GameWeatherListCommand>(&GameWeatherListArguments { all });
    read_back::<GameWeatherSetCommand>(&GameWeatherSetArguments {
      cycle: String::from("w_rain1"),
      cut: all,
    });
  }

  for effect in [Some("fx_rain"), None] {
    read_back::<GameWeatherFxCommand>(&GameWeatherFxArguments {
      effect: effect.map(String::from),
    });
  }

  for track in ["music\\shore_2", "auto"] {
    read_back::<GameMusicSetCommand>(&GameMusicSetArguments {
      track: String::from(track),
    });
  }

  read_back::<GameMusicCommand>(&CommandNoArguments {});
  read_back::<GameMusicListCommand>(&CommandNoArguments {});
  read_back::<GameWeatherCommand>(&CommandNoArguments {});
  read_back::<GameSettingsSaveCommand>(&CommandNoArguments {});
}

/// `camera pose` is the camera group's, so a console assembled without the tools exposes it too.
#[test]
fn exposes_the_camera_pose_from_the_camera_group() {
  let exposed: Vec<String> = console()
    .list_infos()
    .into_iter()
    .filter_map(|info| {
      info
        .signature
        .exposure
        .map(|exposure| format!("{} as {}", info.signature.format_name(), exposure.call))
    })
    .collect();

  assert_eq!(exposed, ["camera pose as pose"]);
  assert_eq!(GameCameraPoseCommand::EXPOSURE, Some(CommandExposure { call: "pose" }));
}
