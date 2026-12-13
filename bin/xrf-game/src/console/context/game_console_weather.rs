use xrf_game_console::ConsoleAnswer;
use xrf_world::{WorldWeatherReport, WorldWeatherTransition};

use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_names::GameWeatherNames;
use crate::weather::game_weather_report_text::GameWeatherReportText;
use crate::weather::game_weather_view::GameWeatherView;

/// Running game weather lent to a console line, with its view. It belongs to presentation: nothing reaches the loop, is
/// recorded or saved.
pub(crate) struct GameConsoleWeather<'a> {
  pub weather: &'a mut GameWeather,
  pub view: &'a dyn GameWeatherView,
}

impl GameConsoleWeather<'_> {
  /// `set_weather` word for an immediate switch instead of a fade.
  pub(crate) const CUT: &'static str = "cut";

  /// `weather_list` word listing every cycle.
  const ALL: &'static str = "all";

  /// Runs `weather`: the requested cycle and the world's last report, at most about 100 ms old.
  pub(crate) fn show(&self) -> ConsoleAnswer {
    let Some(cycle) = self.weather.get_cycle() else {
      return ConsoleAnswer::succeed(vec![String::from(
        "No weather plays: the game has no cycle; set_weather plays one",
      )]);
    };
    let mut lines: Vec<String> = vec![format!("Cycle {cycle}")];
    let report: Option<WorldWeatherReport> = self.view.get_weather_report();

    match &report {
      Some(report) => lines.extend(GameWeatherReportText::describe(report)),
      None => lines.push(String::from("Not reported yet: the world is still reading the cycle")),
    }

    // An effect asked and not yet reported playing, or one the world did not play.
    if let Some(effect) = self.weather.get_effect()
      && report.as_ref().is_none_or(|report| report.effect.is_none())
    {
      lines.push(format!("Effect {effect} asked, not reported playing"));
    }

    ConsoleAnswer::succeed(lines)
  }

  /// Runs `weather_list [all]`: the level's cycles, the starting one first, and how many more exist; `all` lists every
  /// cycle.
  pub(crate) fn list(&self, argument: Option<&str>) -> ConsoleAnswer {
    let names: &GameWeatherNames = self.weather.get_names();

    if argument.is_some_and(|argument| argument.eq_ignore_ascii_case(Self::ALL)) {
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
      "{more} more cycles the game has: weather_list all lists every one"
    ));

    ConsoleAnswer::succeed(lines)
  }

  /// Runs `set_weather <cycle> [cut]`: plays any cycle, as X-Ray's `level.set_weather` does, fading unless `cut`.
  pub(crate) fn set(&mut self, argument: Option<&str>) -> ConsoleAnswer {
    let line: &str = argument.unwrap_or_default().trim();
    let (name, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    let rest: &str = rest.trim();

    if name.is_empty() {
      return ConsoleAnswer::fail("Name a cycle: weather_list names them");
    }

    let transition: WorldWeatherTransition = match rest {
      "" => WorldWeatherTransition::Fade,
      _ if rest.eq_ignore_ascii_case(Self::CUT) => WorldWeatherTransition::Cut,
      _ => return ConsoleAnswer::fail(format!("'{rest}' is no way to take over: give cut or nothing to fade")),
    };

    if !self.weather.has_cycle(name) {
      return ConsoleAnswer::fail(format!(
        "The game has no weather cycle '{name}': weather_list names them"
      ));
    }

    self.weather.play(self.view, name, transition);

    ConsoleAnswer::succeed(vec![if transition == WorldWeatherTransition::Cut {
      format!("Weather cut to {name}")
    } else {
      format!("Weather fading to {name}")
    }])
  }

  /// Runs `set_weather_fx [effect]`: plays an effect, as X-Ray's `level.set_weather_fx` does, or stops the current one.
  pub(crate) fn set_effect(&mut self, argument: Option<&str>) -> ConsoleAnswer {
    let name: &str = argument.unwrap_or_default().trim();

    if name.is_empty() {
      self.weather.play_effect(self.view, None);

      return ConsoleAnswer::succeed(vec![String::from("Weather effect stopped")]);
    }

    if !self.weather.has_effect(name) {
      return ConsoleAnswer::fail(format!("The game has no weather effect '{name}'"));
    }

    self.weather.play_effect(self.view, Some(name));

    ConsoleAnswer::succeed(vec![format!("Weather effect {name} playing")])
  }
}
