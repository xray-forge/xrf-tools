use xrf_game_console::ConsoleAnswer;
use xrf_world::{WorldWeatherReport, WorldWeatherTransition};

use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_names::GameWeatherNames;
use crate::weather::game_weather_view::GameWeatherView;

/// The running game's weather as a console line is lent it, with the view it plays in: what the weather commands show
/// and set. Presentation's alone: nothing here reaches the loop, is recorded or is saved.
pub(crate) struct GameConsoleWeather<'a> {
  pub weather: &'a mut GameWeather,
  pub view: &'a dyn GameWeatherView,
}

impl GameConsoleWeather<'_> {
  /// What `set_weather` takes after a cycle's name to take over at once rather than fade.
  const CUT: &'static str = "cut";

  /// What `weather_list` takes to list every cycle the game has.
  const ALL: &'static str = "all";

  /// `weather`: the cycle asked, and where the world last reported it standing, which is at most about 100 ms old and
  /// never waited for.
  pub(crate) fn show(&self) -> ConsoleAnswer {
    let Some(cycle) = self.weather.get_cycle() else {
      return ConsoleAnswer::succeed(vec![String::from(
        "No weather plays: the level offers no cycle the game has; set_weather plays one",
      )]);
    };
    let mut lines: Vec<String> = vec![format!("Cycle {cycle}")];
    let report: Option<WorldWeatherReport> = self.view.get_weather_report();

    match &report {
      Some(report) => lines.extend(Self::describe_report(report)),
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

  /// `weather_list [all]`: the cycles the level offers, the first being the one it starts in, then how many more the
  /// game has; with `all`, every cycle the game has.
  pub(crate) fn list(&self, argument: Option<&str>) -> ConsoleAnswer {
    let names: &GameWeatherNames = self.weather.get_names();

    if argument.is_some_and(|argument| argument.eq_ignore_ascii_case(Self::ALL)) {
      return ConsoleAnswer::succeed(names.cycles.clone());
    }

    let more: usize = names.cycles.len().saturating_sub(names.offered.len());
    let mut lines: Vec<String> = names
      .offered
      .iter()
      .enumerate()
      .map(|(index, cycle)| {
        if index == 0 {
          format!("{cycle} (the level starts in it)")
        } else {
          cycle.clone()
        }
      })
      .collect();

    if lines.is_empty() {
      lines.push(String::from("The level offers no cycle the game has"));
    }

    lines.push(format!(
      "{more} more cycles the game has: weather_list all lists every one"
    ));

    ConsoleAnswer::succeed(lines)
  }

  /// `set_weather <cycle> [cut]`: plays a cycle the game has, offered by the level or not, as X-Ray's
  /// `level.set_weather` does, fading over from what plays unless `cut` takes over at once.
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

  /// `set_weather_fx [effect]`: plays a weather effect the game has, as X-Ray's `level.set_weather_fx` does, or stops
  /// the one playing for none.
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

  /// The lines a report is shown as: the time of day the weather stands at, the keyframes it blends between and how
  /// far, and the effect the world plays.
  fn describe_report(report: &WorldWeatherReport) -> Vec<String> {
    let mut lines: Vec<String> = vec![format!(
      "At {}, between the keyframes of {} and {}, {:.0} % of the way",
      Self::format_time(report.time),
      Self::format_time(report.between[0]),
      Self::format_time(report.between[1]),
      report.weight * 100.0
    )];

    if let Some(effect) = &report.effect {
      lines.push(format!(
        "Effect {} playing, {:.0} s left",
        effect.name, effect.remaining
      ));
    }

    lines
  }

  /// Seconds since midnight as a clock shows them, `hh:mm`.
  fn format_time(seconds: f32) -> String {
    let minutes: u32 = (seconds / 60.0) as u32;

    format!("{:02}:{:02}", (minutes / 60) % 24, minutes % 60)
  }
}
