use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

use xrf_build_info::BuildInfo;
use xrf_env_flags::EnvFlagReading;
use xrf_game_server::GameFlowStage;
use xrf_game_state::GameRules;
use xrf_renderer_contract::RenderDeviceReport;
use xrf_units::format_duration;

use crate::run::game_run_game::GameRunGame;
use crate::run::game_run_info::GameRunInfo;
use crate::run::game_run_paths::GameRunPaths;
use crate::run::game_run_report_section::GameRunReportSection;
use crate::run::game_run_settings::GameRunSettings;
use crate::run::game_run_state::GameRunState;

/// Text of a run's context, the same in the About panel and in a crash report. A fact that is not known has no row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameRunReport {
  pub sections: Vec<GameRunReportSection>,
}

impl GameRunReport {
  /// Creates the report of a run that has gone on for `uptime`. `state` is `None` when it could not be read.
  pub(crate) fn of(info: &GameRunInfo, state: Option<&GameRunState>, uptime: Duration) -> Self {
    let mut sections: Vec<GameRunReportSection> = vec![
      Self::describe_build(&info.build),
      Self::describe_machine(info, state.and_then(|state| state.device.as_ref())),
      Self::describe_launch(info, uptime),
    ];

    match state {
      Some(state) => {
        sections.extend(state.flow.map(|flow| Self::describe_game(flow, state.game.as_ref())));
        sections.extend(state.settings.as_ref().map(Self::describe_settings));
      }
      None => sections.push(
        GameRunReportSection::new("Game").with("State", String::from("not read, since it was being updated just then")),
      ),
    }

    sections.push(Self::describe_cache(
      &info.paths,
      state.and_then(|state| state.is_caching),
    ));
    sections.push(Self::describe_paths(&info.paths));
    sections.push(Self::describe_environment(&info.environment));

    Self { sections }
  }

  fn describe_build(build: &BuildInfo) -> GameRunReportSection {
    let commit: Option<String> = build.short_commit().map(|commit| {
      let reference: String = build.reference.map(|name| format!(" on {name}")).unwrap_or_default();
      let changes: &str = if build.is_dirty {
        ", with uncommitted changes"
      } else {
        ""
      };

      format!("{commit}{reference}{changes}")
    });

    GameRunReportSection::new("Build")
      .with("Version", format!("{} ({})", build.version, build.kind.as_str()))
      .with("Commit", commit)
      .with("CI run", build.run_id.map(String::from))
      .with("Built", build.built_at.map(String::from))
      .with("Target", build.target.map(String::from))
      .with("Profile", build.profile.map(String::from))
      .with("Optimization", build.optimization.map(String::from))
  }

  fn describe_machine(info: &GameRunInfo, device: Option<&RenderDeviceReport>) -> GameRunReportSection {
    GameRunReportSection::new("Machine")
      .with("System", info.machine.format_system())
      .with("Processor", info.machine.format_processors())
      .with("Memory", info.machine.format_memory())
      .with("GPU", device.map(|device| device.adapter.clone()))
      .with("Driver", device.and_then(|device| device.driver.clone()))
      .with(
        "Graphics API",
        device.map(|device| String::from(device.backend.get_label())),
      )
  }

  fn describe_launch(info: &GameRunInfo, uptime: Duration) -> GameRunReportSection {
    GameRunReportSection::new("Launch")
      .with("Command line", Self::format_command_line(&info.command_line))
      .with(
        "Development commands",
        String::from(if info.is_development { "allowed" } else { "refused" }),
      )
      .with("Process", info.process.to_string())
      .with("Uptime", format_duration(uptime))
  }

  fn describe_game(flow: GameFlowStage, game: Option<&GameRunGame>) -> GameRunReportSection {
    let section: GameRunReportSection = GameRunReportSection::new("Game").with("State", String::from(flow.get_name()));

    let Some(game) = game else {
      return section;
    };

    section
      .with("Level", game.level.clone())
      .with("Seed", game.seed.to_string())
      .with("Difficulties", game.rules.as_ref().and_then(Self::format_difficulties))
      .with("Tick", game.tick.map(|tick| tick.to_string()))
      .with("Recording", Self::format_path(game.record.as_ref()))
      .with("Replay", Self::format_path(game.replay.as_ref()))
  }

  /// Returns each difficulty with what the game plays of it, as `gameplay = veteran`; `None` for a game without one.
  fn format_difficulties(rules: &GameRules) -> Option<String> {
    let difficulties: Vec<String> = rules
      .difficulties
      .iter()
      .map(|(difficulty, choice)| format!("{difficulty} = {choice}"))
      .collect();

    (!difficulties.is_empty()).then(|| difficulties.join(", "))
  }

  fn describe_settings(settings: &GameRunSettings) -> GameRunReportSection {
    settings.changed.iter().fold(
      GameRunReportSection::new("Settings").with("Preset", String::from(settings.preset.get_name())),
      |section, entry| section.with(entry.path.clone(), entry.value.clone()),
    )
  }

  fn describe_cache(paths: &GameRunPaths, is_caching: Option<bool>) -> GameRunReportSection {
    GameRunReportSection::new("Cache")
      .with(
        "State",
        is_caching.map(|is_caching| String::from(if is_caching { "on" } else { "off" })),
      )
      .with(
        "Directory",
        Self::format_path(paths.cache.as_ref()).unwrap_or_else(|| String::from("none")),
      )
  }

  fn describe_paths(paths: &GameRunPaths) -> GameRunReportSection {
    GameRunReportSection::new("Paths")
      .with("Game files", Self::format_path(paths.tree.as_ref()))
      .with(
        "Log",
        Self::format_path(paths.log.as_ref()).unwrap_or_else(|| String::from("none written")),
      )
      .with("Settings", Self::format_path(paths.settings.as_ref()))
      .with("Saves", Self::format_path(paths.saves.as_ref()))
      .with("Screenshots", Self::format_path(paths.screenshots.as_ref()))
      .with("Crash reports", Self::format_path(paths.crashes.as_ref()))
  }

  /// Describes the variables of `environment`, marking a value the game does not take.
  fn describe_environment(environment: &[EnvFlagReading]) -> GameRunReportSection {
    let section: GameRunReportSection = GameRunReportSection::new("Environment");

    if environment.is_empty() {
      return section.with("Variables", String::from("none set"));
    }

    environment.iter().fold(section, |section, reading| {
      let value: &str = reading.value.as_deref().unwrap_or_default();

      section.with(
        reading.name,
        if reading.is_refused() {
          format!("{value} (not valid, the default applies: {})", reading.default)
        } else {
          String::from(value)
        },
      )
    })
  }

  /// Formats `words` so that a shell can take them back, quoting arguments with spaces.
  fn format_command_line(words: &[String]) -> String {
    words
      .iter()
      .map(|word| {
        if word.contains(' ') {
          format!("\"{word}\"")
        } else {
          word.clone()
        }
      })
      .collect::<Vec<String>>()
      .join(" ")
  }

  fn format_path(path: Option<&PathBuf>) -> Option<String> {
    path.map(|path| path.display().to_string())
  }
}

/// Formats the sections in order, a blank line between two.
impl fmt::Display for GameRunReport {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    for (index, section) in self.sections.iter().enumerate() {
      if index > 0 {
        writeln!(formatter)?;
      }

      write!(formatter, "{section}")?;
    }

    Ok(())
  }
}
