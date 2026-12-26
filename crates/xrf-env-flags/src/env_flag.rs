use crate::env_flag_kind::EnvFlagKind;
use crate::env_flag_reading::EnvFlagReading;
use crate::env_flag_value::EnvFlagValue;

/// Environment variable as `ENVIRONMENT.md` documents it; its typed flag reads it.
#[derive(Clone, Copy, Debug)]
pub struct EnvFlag {
  pub name: &'static str,
  pub kind: EnvFlagKind,
  pub value: EnvFlagValue,
  /// Default, applied when the variable is unset or invalid.
  pub default: &'static str,
  /// Binaries or build steps that read it.
  pub readers: &'static [&'static str],
  /// Builds or platforms that read it, when not all do.
  pub condition: Option<&'static str>,
  /// Effect of the variable, in one sentence.
  pub description: &'static str,
}

impl EnvFlag {
  /// Returns the value as set in this process, or `None` when unset.
  pub fn get_raw(&self) -> Option<String> {
    std::env::var_os(self.name).map(|value| value.to_string_lossy().into_owned())
  }

  /// Returns the variable's state in this process.
  pub fn to_reading(self) -> EnvFlagReading {
    self.to_reading_of(self.get_raw())
  }

  /// Returns the variable's state for the value `raw`; a blank one counts as unset.
  pub(crate) fn to_reading_of(self, raw: Option<String>) -> EnvFlagReading {
    let value: Option<String> = raw.filter(|raw| !raw.trim().is_empty());

    EnvFlagReading {
      name: self.name,
      kind: self.kind,
      description: self.description,
      default: self.default,
      applied: value.as_deref().and_then(|raw| self.value.interpret(raw)),
      value,
    }
  }

  /// Reads the value with `parse`, logging a warning when it is set but invalid.
  pub(crate) fn read_as<T>(&self, parse: impl FnOnce(&str) -> Option<T>) -> Option<T> {
    let raw: String = self.get_raw()?;
    let parsed: Option<T> = parse(&raw);

    if parsed.is_none() && !raw.trim().is_empty() {
      log::warn!(
        "{}={raw:?} is not a valid value, so the default applies ({}). Valid values: {}",
        self.name,
        self.default,
        self.value.describe()
      );
    }

    parsed
  }
}
