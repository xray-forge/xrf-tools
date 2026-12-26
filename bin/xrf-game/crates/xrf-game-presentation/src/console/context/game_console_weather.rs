use xrf_game_console::ConsoleAnswer;
use xrf_world::{WorldWeatherReport, WorldWeatherTransition};

use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_names::GameWeatherNames;
use crate::weather::game_weather_report_text::GameWeatherReportText;
use crate::weather::game_weather_view::GameWeatherView;

/// Weather of the running game lent to a console line. It belongs to presentation: nothing is sent to the loop,
/// recorded or saved.
pub(crate) struct GameConsoleWeather<'a> {
  pub(crate) weather: &'a mut GameWeather,
  pub(crate) view: &'a dyn GameWeatherView,
}

impl GameConsoleWeather<'_> {
  /// Runs `weather`: shows the requested cycle and the world's last report, at most about 100 ms old.
  pub(crate) fn show(&self) -> ConsoleAnswer {
    let Some(cycle) = self.weather.get_cycle() else {
      return ConsoleAnswer::succeed(vec![String::from(
        "No weather plays: the game has no cycle; weather set plays one",
      )]);
    };
    let mut lines: Vec<String> = vec![format!("Cycle {cycle}")];
    let report: Option<WorldWeatherReport> = self.view.get_weather_report();

    match &report {
      Some(report) => lines.extend(GameWeatherReportText::describe(report)),
      None => lines.push(String::from("Not reported yet: the world is still reading the cycle")),
    }

    // The effect was requested, but the world does not report it playing.
    if let Some(effect) = self.weather.get_effect()
      && report.as_ref().is_none_or(|report| report.effect.is_none())
    {
      lines.push(format!("Effect {effect} asked, not reported playing"));
    }

    ConsoleAnswer::succeed(lines)
  }

  /// Runs `weather list [all]`: lists the level's cycles, the starting one first, with the number of others.
  ///
  /// `is_all` lists every cycle instead.
  pub(crate) fn list(&self, is_all: bool) -> ConsoleAnswer {
    let names: &GameWeatherNames = self.weather.get_names();

    if is_all {
      return ConsoleAnswer::succeed(names.cycles.clone());
    }

    let more: usize = names.cycles.len().saturating_sub(names.offered.len());
    let mut lines: Vec<String> = names
      .offered
      .iter()
      .map(|cycle| {
        if names.start.as_ref() == Some(cycle) {
          format!("{cycle} (the level starts in it)")
        } else {
          cycle.clone()
        }
      })
      .collect();

    if lines.is_empty() {
      lines.push(match &names.start {
        Some(start) => format!("The level offers no cycle the game has, so it starts in {start}"),
        None => String::from("The game has no cycle"),
      });
    }

    lines.push(format!(
      "{more} more cycles the game has: weather list all lists every one"
    ));

    ConsoleAnswer::succeed(lines)
  }

  /// Runs `weather set <cycle> [cut]`: plays any cycle `name` by `transition`, as X-Ray's `level.set_weather` does.
  pub(crate) fn set(&mut self, name: &str, transition: WorldWeatherTransition) -> ConsoleAnswer {
    if !self.weather.has_cycle(name) {
      return ConsoleAnswer::fail(format!(
        "The game has no weather cycle '{name}': weather list names them"
      ));
    }

    self.weather.play(self.view, name, transition);

    ConsoleAnswer::succeed(vec![if transition == WorldWeatherTransition::Cut {
      format!("Weather cut to {name}")
    } else {
      format!("Weather fading to {name}")
    }])
  }

  /// Runs `weather fx [effect]`: plays effect `name`, as X-Ray's `level.set_weather_fx` does, or stops the current one
  /// for `None`.
  pub(crate) fn set_effect(&mut self, name: Option<&str>) -> ConsoleAnswer {
    let Some(name) = name else {
      self.weather.play_effect(self.view, None);

      return ConsoleAnswer::succeed(vec![String::from("Weather effect stopped")]);
    };

    if !self.weather.has_effect(name) {
      return ConsoleAnswer::fail(format!("The game has no weather effect '{name}'"));
    }

    self.weather.play_effect(self.view, Some(name));

    ConsoleAnswer::succeed(vec![format!("Weather effect {name} playing")])
  }
}
