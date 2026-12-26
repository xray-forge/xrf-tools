use std::fmt;

use serde::Serialize;

use crate::build_kind::BuildKind;

/// Provenance of a binary, recorded when it was compiled.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct BuildInfo {
  /// Crate version of the binary.
  pub version: &'static str,
  /// Kind of the build, such as a development or an optimized one.
  pub kind: BuildKind,
  /// Full hash of the source commit.
  pub commit: Option<&'static str>,
  /// Branch or tag of the build.
  pub reference: Option<&'static str>,
  /// Whether the binary's sources had uncommitted changes or untracked files; also true when Git could not tell.
  pub is_dirty: bool,
  /// Time the build script ran, in RFC 3339.
  pub built_at: Option<&'static str>,
  /// Target triple of the binary.
  pub target: Option<&'static str>,
  /// Version line of the compiler.
  pub rustc: Option<&'static str>,
  /// Cargo profile name.
  pub profile: Option<&'static str>,
  /// Optimization level, with the link-time optimization and codegen units that the environment overrode, or
  /// `profile default` for each it did not.
  pub optimization: Option<&'static str>,
  /// Identifier of the CI run; `None` for a local build.
  pub run_id: Option<&'static str>,
}

impl BuildInfo {
  /// Returns the first seven characters of the commit, or all of a shorter one.
  pub fn short_commit(&self) -> Option<&'static str> {
    // Cuts at a character boundary, since a `GITHUB_SHA` override may not be a hash.
    self
      .commit
      .map(|commit| commit.char_indices().nth(7).map_or(commit, |(end, _)| &commit[..end]))
  }

  /// Returns the tool version to record in the binary's output: the crate version, with the short commit when known.
  pub fn get_tool_version(&self) -> String {
    match self.short_commit() {
      Some(commit) => format!("{} ({commit})", self.version),
      None => self.version.to_string(),
    }
  }
}

impl fmt::Display for BuildInfo {
  /// Writes the version and kind, then one labelled line per recorded field.
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    writeln!(formatter, "{} ({})", self.version, self.kind.as_str())?;

    if let Some(commit) = self.commit {
      let dirty: &str = if self.is_dirty { " (dirty)" } else { "" };
      let reference: String = self.reference.map(|it| format!(" on {it}")).unwrap_or_default();

      writeln!(formatter, "commit:       {commit}{reference}{dirty}")?;
    }

    for (label, value) in [
      ("built at:    ", self.built_at),
      ("target:      ", self.target),
      ("rustc:       ", self.rustc),
      ("profile:     ", self.profile),
      ("optimization:", self.optimization),
      ("workflow run:", self.run_id),
    ] {
      if let Some(value) = value {
        writeln!(formatter, "{label} {value}")?;
      }
    }

    Ok(())
  }
}

/// Reads back the metadata that [`BuildInfoEmitter::emit`](crate::BuildInfoEmitter::emit) recorded for the binary being
/// compiled.
#[macro_export]
macro_rules! build_info {
  () => {
    $crate::BuildInfo {
      version: env!("CARGO_PKG_VERSION"),
      kind: $crate::BuildKind::from_recorded(option_env!("XRF_BUILD_KIND")),
      commit: option_env!("XRF_BUILD_COMMIT"),
      reference: option_env!("XRF_BUILD_REF"),
      is_dirty: matches!(option_env!("XRF_BUILD_DIRTY"), Some("true")),
      built_at: option_env!("XRF_BUILD_TIMESTAMP"),
      target: option_env!("XRF_BUILD_TARGET"),
      rustc: option_env!("XRF_BUILD_RUSTC"),
      profile: option_env!("XRF_BUILD_PROFILE"),
      optimization: option_env!("XRF_BUILD_OPTIMIZATION"),
      run_id: option_env!("XRF_BUILD_RUN_ID"),
    }
  };
}

#[cfg(test)]
mod tests {
  use crate::build_info::BuildInfo;
  use crate::build_kind::BuildKind;

  fn build(commit: Option<&'static str>) -> BuildInfo {
    BuildInfo {
      version: "1.2.3",
      kind: BuildKind::Development,
      commit,
      reference: Some("main"),
      is_dirty: true,
      built_at: Some("2026-10-25T12:00:00Z"),
      target: None,
      rustc: None,
      profile: Some("release"),
      optimization: None,
      run_id: None,
    }
  }

  #[test]
  fn a_short_commit_is_the_first_seven_characters() {
    assert_eq!(build(Some("1c84ad228f00")).short_commit(), Some("1c84ad2"));
    assert_eq!(
      build(Some("1c84")).short_commit(),
      Some("1c84"),
      "a shorter value is kept whole"
    );
    assert_eq!(build(None).short_commit(), None);
  }

  #[test]
  fn a_tool_version_names_the_commit_where_the_build_knows_it() {
    assert_eq!(build(Some("1c84ad228f00")).get_tool_version(), "1.2.3 (1c84ad2)");
    assert_eq!(build(None).get_tool_version(), "1.2.3");
  }

  #[test]
  fn a_short_commit_cuts_an_unvalidated_override_at_a_character() {
    assert_eq!(build(Some("коміт-без-хешу")).short_commit(), Some("коміт-б"));
  }

  #[test]
  fn the_display_skips_what_the_build_could_not_record() {
    assert_eq!(
      build(Some("1c84ad228f00")).to_string(),
      "1.2.3 (development)\n\
       commit:       1c84ad228f00 on main (dirty)\n\
       built at:     2026-10-25T12:00:00Z\n\
       profile:      release\n"
    );
  }

  #[test]
  fn the_display_drops_the_reference_and_dirty_flag_without_a_commit() {
    assert_eq!(
      build(None).to_string(),
      "1.2.3 (development)\n\
       built at:     2026-10-25T12:00:00Z\n\
       profile:      release\n"
    );
  }
}
