use env_filter::Filter;
use log::LevelFilter;
use xrf_env_flags::EnvFlags;

use crate::levels::log_level_change::LogLevelChange;

/// The filter rules every log of the application shares, read once, so the backend's records and the UI's answer to
/// one `RUST_LOG`.
#[derive(Debug)]
pub struct LogFilter {
  /// The directives in `RUST_LOG`'s syntax, none where it is not set.
  directives: Option<String>,
}

impl LogFilter {
  /// The level every record is filtered at where no directive is given. Debug builds trace every command dispatch;
  /// release keeps the info lines the commands write, which is what makes a user's log useful in a bug report.
  const DEFAULT_LEVEL: LevelFilter = match cfg!(debug_assertions) {
    true => LevelFilter::Debug,
    false => LevelFilter::Info,
  };

  /// Dependencies held to warnings where no directive is given: the GPU stack logs at debug for every shader it
  /// compiles, naga each overload it weighs, millions of lines that slow the render thread and bury the log. A
  /// `RUST_LOG` directive naming one brings it back.
  const QUIET_TARGETS: [&'static str; 4] = ["naga", "wgpu", "wgpu_core", "wgpu_hal"];

  /// The rules `RUST_LOG` sets.
  pub fn from_environment() -> Self {
    Self {
      directives: EnvFlags::RUST_LOG.read_text(),
    }
  }

  /// The default rules, as with no `RUST_LOG`.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn without_directives() -> Self {
    Self { directives: None }
  }

  /// The rules `directives` set, spelled as `RUST_LOG` spells them.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn from_directives(directives: &str) -> Self {
    Self {
      directives: Some(String::from(directives)),
    }
  }

  /// The filter the directives make, else [`Self::DEFAULT_LEVEL`] with [`Self::QUIET_TARGETS`] at warnings: the one the
  /// process's logger starts with. It only answers whether a record passes, so a log written apart from the process's
  /// logger follows the same rules.
  pub fn build_filter(&self) -> Filter {
    self.build_filter_with(&[])
  }

  /// The filter [`Self::build_filter`] makes with `changes` laid over it, each the level of every target its name
  /// starts, or of every target where it names none. A change replaces a directive of the same name and leaves the
  /// rest, so the longest name matching a target still decides it: every target lowered to debug leaves naga at
  /// warnings unless naga is named.
  pub fn build_filter_with(&self, changes: &[LogLevelChange]) -> Filter {
    let mut filter: env_filter::Builder = env_filter::Builder::new();

    match &self.directives {
      Some(directives) => {
        filter.parse(directives);
      }
      None => {
        filter.filter_level(Self::DEFAULT_LEVEL);

        for target in Self::QUIET_TARGETS {
          filter.filter_module(target, LevelFilter::Warn);
        }
      }
    }

    for change in changes {
      filter.filter(change.target.as_deref(), change.level);
    }

    filter.build()
  }

  /// The rules as a person reads them: `RUST_LOG` as written, else the default level and the targets held to warnings.
  pub fn describe(&self) -> String {
    match &self.directives {
      Some(directives) => format!("RUST_LOG '{directives}'"),
      None => format!(
        "{} for every target, {} at warn (no RUST_LOG)",
        Self::DEFAULT_LEVEL.as_str().to_lowercase(),
        Self::QUIET_TARGETS.join(", ")
      ),
    }
  }

  /// The name each directive gives, cut as env_filter cuts it: every comma-separated directive before a `/` message
  /// filter, trimmed, up to its `=`. A directive that is a bare level gives that level, which names no target anyone
  /// logs at. env_filter keeps its own cut private, so a change to its directive syntax must be followed here.
  pub fn list_names(&self) -> Vec<&str> {
    self
      .directives
      .as_deref()
      .and_then(|directives| directives.split('/').next())
      .into_iter()
      .flat_map(|directives| directives.split(','))
      .map(str::trim)
      .filter(|directive| !directive.is_empty())
      .filter_map(|directive| directive.split('=').next())
      .collect()
  }
}
