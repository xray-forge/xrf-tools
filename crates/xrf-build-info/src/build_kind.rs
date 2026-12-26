use serde::Serialize;

/// Kind of a build.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum BuildKind {
  /// Built on a developer machine.
  Local,
  /// CI build made for fast turnaround rather than size.
  Development,
  /// Release build with the full optimization of the release profile.
  Optimized,
}

impl BuildKind {
  /// Returns the spelling used by `XRF_BUILD_KIND` and serialization.
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Local => "local",
      Self::Development => "development",
      Self::Optimized => "optimized",
    }
  }

  /// Parses the recorded `XRF_BUILD_KIND`; an unknown or missing value is [`Self::Local`].
  pub const fn from_recorded(value: Option<&str>) -> Self {
    let Some(recorded) = value else {
      return Self::Local;
    };

    // A `const fn` cannot compare strings, so this compares bytes.
    match recorded.as_bytes() {
      b"development" => Self::Development,
      b"optimized" => Self::Optimized,
      _ => Self::Local,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::BuildKind;

  #[test]
  fn a_recorded_kind_reads_back_as_its_spelling() {
    for kind in [BuildKind::Development, BuildKind::Optimized] {
      assert_eq!(BuildKind::from_recorded(Some(kind.as_str())), kind);
    }
  }

  #[test]
  fn anything_else_recorded_is_local() {
    assert_eq!(BuildKind::from_recorded(None), BuildKind::Local);
    assert_eq!(BuildKind::from_recorded(Some("")), BuildKind::Local);
    assert_eq!(
      BuildKind::from_recorded(Some("Optimized")),
      BuildKind::Local,
      "the spelling is case-sensitive"
    );
  }
}
