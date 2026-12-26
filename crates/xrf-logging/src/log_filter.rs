use env_filter::Filter;
use log::LevelFilter;
use xrf_env_flags::EnvFlags;

use crate::levels::log_level_change::LogLevelChange;

/// Filter rules shared by every log of the application, read once from `RUST_LOG`.
#[derive(Debug)]
pub struct LogFilter {
  /// Directives in `RUST_LOG` syntax, if set.
  directives: Option<String>,
  /// The host's rules without directives, in `RUST_LOG` syntax; `None` uses the build default.
  defaults: Option<&'static str>,
}

impl LogFilter {
  /// Level without directives: debug in debug builds, info in release so user logs help bug reports.
  const DEFAULT_LEVEL: LevelFilter = match cfg!(debug_assertions) {
    true => LevelFilter::Debug,
    false => LevelFilter::Info,
  };

  /// Dependencies held at warn without directives because they flood debug output: the GPU stack, NVIDIA's NGX runtime
  /// (forwarded as `xrf_dlss::ngx`) and Symphonia's decoders, which log a line per sound opened.
  ///
  /// A name covers every target it prefixes, and a `RUST_LOG` directive naming one overrides it.
  const QUIET_TARGETS: [&'static str; 7] = [
    "naga",
    "wgpu",
    "wgpu_core",
    "wgpu_hal",
    "offset_allocator",
    "xrf_dlss::ngx",
    "symphonia",
  ];

  /// Reads the rules from `RUST_LOG`.
  pub fn from_environment() -> Self {
    Self {
      directives: EnvFlags::RUST_LOG.read_text(),
      defaults: None,
    }
  }

  /// Returns the default rules, as without `RUST_LOG`.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn without_directives() -> Self {
    Self {
      directives: None,
      defaults: None,
    }
  }

  /// Creates rules from `directives` in `RUST_LOG` syntax.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn from_directives(directives: &str) -> Self {
    Self {
      directives: Some(String::from(directives)),
      defaults: None,
    }
  }

  /// Replaces the build default used without directives by `defaults`, in `RUST_LOG` syntax, for a quieter host such as
  /// a server.
  #[must_use]
  pub fn with_defaults(self, defaults: &'static str) -> Self {
    Self {
      defaults: Some(defaults),
      ..self
    }
  }

  /// Builds the start filter: the directives, else the host's defaults, else `Self::DEFAULT_LEVEL` with
  /// `Self::QUIET_TARGETS` at warn.
  pub fn build_filter(&self) -> Filter {
    self.build_filter_with(&[])
  }

  /// Builds the filter with `changes` applied over the rules.
  ///
  /// A change replaces the directive of the same name, and the longest matching name decides: setting every target to
  /// debug leaves naga at warn.
  pub fn build_filter_with(&self, changes: &[LogLevelChange]) -> Filter {
    let mut filter: env_filter::Builder = env_filter::Builder::new();

    match (&self.directives, self.defaults) {
      (Some(directives), _) => {
        filter.parse(directives);
      }
      (None, Some(defaults)) => {
        filter.parse(defaults);
      }
      (None, None) => {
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

  /// Describes the active rules for people.
  pub fn describe(&self) -> String {
    match (&self.directives, self.defaults) {
      (Some(directives), _) => format!("RUST_LOG '{directives}'"),
      (None, Some(defaults)) => format!("'{defaults}' (no RUST_LOG)"),
      (None, None) => format!(
        "{} for every target, {} at warn (no RUST_LOG)",
        Self::DEFAULT_LEVEL.as_str().to_lowercase(),
        Self::QUIET_TARGETS.join(", ")
      ),
    }
  }

  /// Returns the target name of each directive: the text before any `/` filter and `=`, trimmed.
  ///
  /// It must follow env_filter's private directive syntax.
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
