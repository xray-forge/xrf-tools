use xrf_game_devtools::{
  DevtoolsPanel, DevtoolsTable, DevtoolsTableColumn, DevtoolsWeather, DevtoolsWeatherPanel, DevtoolsWeatherRequest,
};
use xrf_game_loop::{LoopFrame, LoopPace};
use xrf_game_state::{GameClock, GameFrame, GamePauseReason};
use xrf_game_wire::{CommandDeclaration, CommandRefusal};
use xrf_world::WorldWeatherReport;

use crate::console::commands::game_weather_commands::GameWeatherCommands;
use crate::console::commands::pace::game_pause_arguments::GamePauseArguments;
use crate::console::commands::pace::game_pause_command::GamePauseCommand;
use crate::console::commands::pace::game_step_arguments::GameStepArguments;
use crate::console::commands::pace::game_step_command::GameStepCommand;
use crate::console::commands::time::game_time_factor_arguments::GameTimeFactorArguments;
use crate::console::commands::time::game_time_factor_command::GameTimeFactorCommand;
use crate::console::commands::time::game_time_of_day_arguments::GameTimeOfDayArguments;
use crate::console::commands::time::game_time_of_day_command::GameTimeOfDayCommand;
use crate::console::game_console_state::GameConsoleState;
use crate::tools::devtools::game_panel_ask::GamePanelAsk;
use crate::tools::devtools::game_panel_context::GamePanelContext;
use crate::tools::devtools::game_panel_source::GamePanelSource;
use crate::tools::read::weather::game_weather_shown::GameWeatherShown;
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_names::GameWeatherNames;
use crate::weather::game_weather_report_text::GameWeatherReportText;

/// Game side of the weather and time panel: fills it while open with day, pace, requested weather, level cycles,
/// effects and the view's report and mix, plus why controls are unavailable. Asks become each command's own line
/// (`create_*_line`), so the panel sets, refuses and answers as the console does.
#[derive(Debug, Default)]
pub(crate) struct GameWeatherPanel {
  view: DevtoolsWeatherPanel,
  /// Weather the lists were built from, so they rebuild only on change.
  shown: Option<GameWeather>,
}

impl GameWeatherPanel {
  /// Reason controls are unavailable without a game.
  const NO_GAME: &'static str = GameConsoleState::NO_GAME;

  /// Reason time cannot be set during a replay.
  const REPLAYING: &'static str = "A replay plays: the recording sets the time";

  pub(crate) fn get_view_mut(&mut self) -> &mut DevtoolsWeatherPanel {
    &mut self.view
  }

  /// Shows `weather`'s offered cycles, or every game cycle where the level offers none, its effects and requested
  /// cycle.
  fn show_names(view: &mut DevtoolsWeather, weather: Option<&GameWeather>) {
    view.cycles = weather.map_or_else(Vec::new, |weather| {
      let names: &GameWeatherNames = weather.get_names();

      if names.offered.is_empty() {
        names.cycles.clone()
      } else {
        names.offered.clone()
      }
    });
    view.effects = weather.map_or_else(Vec::new, |weather| weather.get_names().effects.clone());
    view.cycle = weather.and_then(GameWeather::get_cycle).map(str::to_owned);
  }

  /// Describes day and weather: `frame`'s time and factor, loop `pace`, requested cycle and `report` lines, or why
  /// there are none.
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
      || String::from("No cycle plays: the game has none"),
      |cycle| format!("Cycle {cycle}"),
    ));

    match report {
      Some(report) => lines.extend(GameWeatherReportText::describe(report)),
      None => lines.push(String::from(GameWeatherShown::UNREPORTED)),
    }

    lines
  }

  /// Creates the mix table from `report`, grouped as OpenXRay's weather editor groups a keyframe: sun, sky, fog, rain,
  /// wind, thunderbolts and ambient, then modifiers reaching the camera.
  fn create_mix(report: &WorldWeatherReport) -> DevtoolsTable {
    let mut table: DevtoolsTable = DevtoolsTable::new(vec![
      DevtoolsTableColumn::text("value"),
      DevtoolsTableColumn::text("now"),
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

  /// The built `line`, clearing `refusal`, the panel's refusal where it was given; none for a refused one, kept as
  /// `refusal` to show there.
  fn take_line(line: Result<String, CommandRefusal>, refusal: &mut Option<String>) -> Option<String> {
    match line {
      Ok(line) => {
        *refusal = None;

        Some(line)
      }
      Err(refused) => {
        *refusal = Some(refused.to_string());

        None
      }
    }
  }
}

impl GamePanelSource for GameWeatherPanel {
  fn lend_view(&mut self) -> &mut dyn DevtoolsPanel {
    self.get_view_mut()
  }

  /// Fills the panel: day, requested weather and lists (rebuilt on change), the view's report, and why weather or time
  /// cannot be set (no game, or replay for time).
  fn fill(&mut self, context: &GamePanelContext<'_>) {
    let GameWeatherShown { frame, report } = GameWeatherShown::read(context);
    let pace: Option<&LoopPace> = context.pace.as_ref();
    let view: &mut DevtoolsWeather = self.view.get_weather_mut();

    if self.shown.as_ref() != context.weather {
      Self::show_names(view, context.weather);
      self.shown = context.weather.cloned();
    }

    view.now = Self::create_now(frame.as_deref(), pace, context.weather, report.as_ref());
    view.is_paused = pace.is_some_and(|pace| pace.is_still_by(GamePauseReason::DEVELOPER));
    view.pace_unavailable = pace.is_none().then(|| String::from(Self::NO_GAME));
    view.mix = report.as_ref().map_or_else(DevtoolsTable::default, Self::create_mix);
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
    view.weather_unavailable = context.weather.is_none().then(|| String::from(Self::NO_GAME));
    view.time_unavailable = match context.game_loop {
      None => Some(String::from(Self::NO_GAME)),
      Some(game_loop) if game_loop.is_replaying() => Some(String::from(Self::REPLAYING)),
      Some(_) => None,
    };
  }

  /// Takes asks as console lines. One whose value no line takes is refused in the panel, under where it was given,
  /// until one there is taken.
  fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    let weather: &mut DevtoolsWeather = self.view.get_weather_mut();
    let asked: Vec<DevtoolsWeatherRequest> = weather.take_asked();

    asked
      .into_iter()
      .filter_map(|ask| match ask {
        DevtoolsWeatherRequest::Cycle { name, is_cut } => Some(GameWeatherCommands::create_weather_line(&name, is_cut)),
        DevtoolsWeatherRequest::Effect(name) => Some(GameWeatherCommands::create_effect_line(name.as_deref())),
        DevtoolsWeatherRequest::TimeOfDay(time) => Self::take_line(
          GameTimeOfDayCommand::create_line(&GameTimeOfDayArguments { time: Some(time) }),
          &mut weather.time_refusal,
        ),
        DevtoolsWeatherRequest::TimeFactor(factor) => Self::take_line(
          GameTimeFactorCommand::create_line(&GameTimeFactorArguments { factor: Some(factor) }),
          &mut weather.time_refusal,
        ),
        DevtoolsWeatherRequest::Pause(is_paused) => Self::take_line(
          GamePauseCommand::create_line(&GamePauseArguments {
            switch: Some(is_paused),
          }),
          &mut weather.pace_refusal,
        ),
        DevtoolsWeatherRequest::Step(ticks) => Self::take_line(
          GameStepCommand::create_line(&GameStepArguments { ticks: Some(ticks) }),
          &mut weather.pace_refusal,
        ),
      })
      .map(GamePanelAsk::Console)
      .collect()
  }
}
