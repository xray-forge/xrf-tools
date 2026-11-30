use xrf_game_developer::{
  DeveloperPanel, DeveloperTable, DeveloperTableColumn, DeveloperWeather, DeveloperWeatherAsk, DeveloperWeatherPanel,
};
use xrf_game_loop::{LoopFrame, LoopPace};
use xrf_world::WorldWeatherReport;

use crate::console::commands::game_pace_commands::GamePaceCommands;
use crate::console::commands::game_time_commands::GameTimeCommands;
use crate::console::commands::game_weather_commands::GameWeatherCommands;
use crate::console::game_console_state::GameConsoleState;
use crate::console::game_console_switch::GameConsoleSwitch;
use crate::developer::game_panel_ask::GamePanelAsk;
use crate::developer::game_panel_lent::GamePanelLent;
use crate::developer::game_panel_source::GamePanelSource;
use crate::state::game_frame::GameFrame;
use crate::state::game_pause_reason::GamePauseReason;
use crate::time::game_clock::GameClock;
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_report_text::GameWeatherReportText;
use crate::weather::game_weather_shown::GameWeatherShown;

/// The game's side of the weather and time panel: what it fills the panel with while it is open (the latest frame's
/// day, the loop's pace, the weather presentation asked with the level's cycles and the game's effects, and the view's
/// latest weather report as lines and as the mix it shows), why the weather, the time or the pace cannot be set now,
/// and the console lines its asks become, each its command's own (`create_*_line`), so a cycle, an effect, a time, a factor, a pause or a step set in the panel
/// is set as the console sets it, refused the same way, the answer shown in the drawer.
#[derive(Debug, Default)]
pub(crate) struct GameWeatherPanel {
  view: DeveloperWeatherPanel,
  /// The weather the lists were last made from, so they are made again only once it changes.
  shown: Option<GameWeather>,
}

impl GameWeatherPanel {
  /// Why the panel's controls cannot be used while no game runs: what the console answers their lines then.
  const NO_GAME: &'static str = GameConsoleState::NO_GAME;

  /// Why the time cannot be set while a replay plays, which lets live commands go.
  const REPLAYING: &'static str = "A replay plays: the recording sets the time";

  pub(crate) fn get_view_mut(&mut self) -> &mut DeveloperWeatherPanel {
    &mut self.view
  }

  /// Shows `weather`'s lists, the level's offered cycles and the game's effects, and the cycle asked.
  fn show_names(view: &mut DeveloperWeather, weather: Option<&GameWeather>) {
    view.cycles = weather.map_or_else(Vec::new, |weather| weather.get_names().offered.clone());
    view.effects = weather.map_or_else(Vec::new, |weather| weather.get_names().effects.clone());
    view.cycle = weather.and_then(GameWeather::get_cycle).map(str::to_owned);
  }

  /// Where the day and the weather stand: the latest `frame`'s time and factor, how the loop moves by `pace`, the cycle
  /// `weather` asked, and `report`'s lines, or why there are none.
  fn create_now(
    frame: Option<&LoopFrame<GameFrame>>,
    pace: Option<&LoopPace>,
    weather: Option<&GameWeather>,
    report: Option<&WorldWeatherReport>,
  ) -> Vec<String> {
    let Some(weather) = weather else {
      return vec![String::from(Self::NO_GAME)];
    };
    let mut lines: Vec<String> = Vec::new();

    if let Some(frame) = frame {
      lines.push(format!(
        "{} game time at {} game seconds a second, tick {}",
        GameClock::format_time_of_day(frame.state.time_of_day),
        frame.state.time_factor,
        frame.tick
      ));
    }

    if let Some(pace) = pace {
      lines.push(format!("Game {pace}"));
    }

    lines.push(weather.get_cycle().map_or_else(
      || String::from("No cycle plays: the level offers none the game has"),
      |cycle| format!("Cycle {cycle}"),
    ));

    match report {
      Some(report) => lines.extend(GameWeatherReportText::describe(report)),
      None => lines.push(String::from(GameWeatherShown::UNREPORTED)),
    }

    lines
  }

  /// What `report`'s mix holds that the eye reads, a row each, as OpenXRay's weather editor groups a keyframe's values:
  /// the sun, the sky, the fog, the rain, the wind, the thunderbolts and the ambient; then how many of the level's
  /// modifiers reach the camera.
  fn create_mix(report: &WorldWeatherReport) -> DeveloperTable {
    let mut table: DeveloperTable = DeveloperTable::new(vec![
      DeveloperTableColumn::text("value"),
      DeveloperTableColumn::text("now"),
    ]);
    let color = |color: &[f32]| {
      color
        .iter()
        .map(|component| format!("{component:.2}"))
        .collect::<Vec<String>>()
        .join(" ")
    };
    let named = |name: Option<&str>| {
      name
        .filter(|name| !name.is_empty())
        .map_or_else(|| String::from("-"), str::to_owned)
    };
    let rows: [(&str, String); 16] = [
      ("sun color", color(&report.current.sun_color)),
      ("sun flare", named(report.current.sun.as_deref())),
      ("sky texture", named(Some(&report.current.sky_texture))),
      ("sky color", color(&report.current.sky_color)),
      ("hemi color", color(&report.current.hemi_color)),
      ("clouds texture", named(Some(&report.current.clouds_texture))),
      ("ambient color", color(&report.current.ambient_color)),
      ("far plane", format!("{:.0}", report.current.far_plane)),
      ("fog distance", format!("{:.0}", report.current.fog_distance)),
      ("fog density", format!("{:.3}", report.current.fog_density)),
      ("fog color", color(&report.current.fog_color)),
      ("rain density", format!("{:.2}", report.current.rain_density)),
      (
        "wind",
        format!(
          "{:.1} m/s at {:.0}°",
          report.current.wind_speed,
          report.current.wind_direction.to_degrees()
        ),
      ),
      ("thunderbolts", named(report.current.thunderbolt_collection.as_deref())),
      ("ambient", named(report.current.ambient.as_deref())),
      ("modifiers in reach", report.modifiers.to_string()),
    ];

    for (name, value) in rows {
      table.push(vec![String::from(name), value]);
    }

    table
  }
}

impl GamePanelSource for GameWeatherPanel {
  fn lend_view(&mut self) -> &mut dyn DeveloperPanel {
    self.get_view_mut()
  }

  /// Fills the panel: the latest frame's day, the weather asked and its lists (made again only once the weather
  /// changed), the view's report read once, and why the weather or the time cannot be set now: neither while no game
  /// runs, the time while a replay plays.
  fn fill(&mut self, lent: &GamePanelLent<'_>) {
    let GameWeatherShown { frame, report } = GameWeatherShown::read(lent);
    let pace: Option<LoopPace> = lent.game_loop.map(|game_loop| game_loop.get_feed().get_pace());
    let view: &mut DeveloperWeather = self.view.get_weather_mut();

    if self.shown.as_ref() != lent.weather {
      Self::show_names(view, lent.weather);
      self.shown = lent.weather.cloned();
    }

    view.now = Self::create_now(frame.as_deref(), pace.as_ref(), lent.weather, report.as_ref());
    view.is_paused = pace
      .as_ref()
      .is_some_and(|pace| pace.is_still_by(GamePauseReason::DEVELOPER));
    view.pace_unavailable = pace.is_none().then(|| String::from(Self::NO_GAME));
    view.mix = report.as_ref().map_or_else(DeveloperTable::default, Self::create_mix);
    view.effect = report
      .as_ref()
      .and_then(|report| report.effect.as_ref())
      .map(|effect| effect.name.clone());
    view.next_keyframe = report
      .as_ref()
      .map(|report| GameClock::format_time_of_day(report.between[1]));
    view.time_of_day = frame.as_deref().map_or_else(String::new, |frame| {
      GameClock::format_time_of_day(frame.state.time_of_day)
    });
    view.time_factor = frame.as_deref().map(|frame| frame.state.time_factor);
    view.weather_unavailable = lent.weather.is_none().then(|| String::from(Self::NO_GAME));
    view.time_unavailable = match lent.game_loop {
      None => Some(String::from(Self::NO_GAME)),
      Some(game_loop) if game_loop.is_replaying() => Some(String::from(Self::REPLAYING)),
      Some(_) => None,
    };
  }

  /// What the panel asked since the last take, each as the console line that sets it.
  fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    self
      .view
      .get_weather_mut()
      .take_asked()
      .into_iter()
      .map(|ask| match ask {
        DeveloperWeatherAsk::Cycle { name, is_cut } => GameWeatherCommands::create_weather_line(&name, is_cut),
        DeveloperWeatherAsk::Effect(name) => GameWeatherCommands::create_effect_line(name.as_deref()),
        DeveloperWeatherAsk::TimeOfDay(time) => GameTimeCommands::create_time_line(&time),
        DeveloperWeatherAsk::TimeFactor(factor) => GameTimeCommands::create_factor_line(factor),
        DeveloperWeatherAsk::Pause(is_paused) => {
          GamePaceCommands::create_pause_line(Some(GameConsoleSwitch::of(is_paused)))
        }
        DeveloperWeatherAsk::Step(ticks) => GamePaceCommands::create_step_line(ticks),
      })
      .map(GamePanelAsk::Console)
      .collect()
  }
}
