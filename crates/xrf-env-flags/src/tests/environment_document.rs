use std::fmt::Write;

use crate::env_flag::EnvFlag;
use crate::env_flag_kind::EnvFlagKind;
use crate::env_flag_value::EnvFlagValue;
use crate::env_flags::EnvFlags;

/// The repository's `ENVIRONMENT.md`, written from the table.
pub(crate) struct EnvironmentDocument;

/// The variables of one kind, under a heading of their own.
struct DocumentSection {
  kind: EnvFlagKind,
  title: &'static str,
  summary: &'static str,
}

impl EnvironmentDocument {
  const SECTIONS: [DocumentSection; 3] = [
    DocumentSection {
      kind: EnvFlagKind::Runtime,
      title: "Runtime",
      summary: "Read by a running binary. Set them in the environment that starts it.",
    },
    DocumentSection {
      kind: EnvFlagKind::PassThrough,
      title: "Passed through",
      summary: "Read by third-party libraries. The application logs them at startup along with its own.",
    },
    DocumentSection {
      kind: EnvFlagKind::Build,
      title: "Build",
      summary: "Read during the build, by a build script or CI.",
    },
  ];

  pub(crate) fn format() -> String {
    let mut document: String = format!(
      "# Environment variables\n\n\
       Every environment variable the workspace reads. This file is generated from `EnvFlags::ALL` in \
       `crates/xrf-env-flags`: edit the table there, then run its test with `XRF_TEST_UPDATE_SNAPSHOTS=1` to rewrite \
       this file.\n\n\
       Runtime switches accept {}. Runtime choices accept their names in any case. An unrecognised value is logged \
       as a warning, and the default applies. Passed-through and build variables follow their own readers' rules, \
       described with each. The application logs every variable that is set at startup and lists them in Settings, \
       About.\n",
      EnvFlagValue::Switch.describe()
    );

    for section in Self::SECTIONS {
      let _ = write!(document, "\n## {}\n\n{}\n", section.title, section.summary);

      for flag in EnvFlags::ALL.iter().filter(|flag| flag.kind == section.kind) {
        Self::write_flag(&mut document, flag);
      }
    }

    document
  }

  fn write_flag(document: &mut String, flag: &EnvFlag) {
    let readers: Vec<String> = flag.readers.iter().map(|reader| format!("`{reader}`")).collect();

    let _ = write!(document, "\n### `{}`\n\n{}\n\n", flag.name, flag.description);
    let _ = writeln!(document, "- Takes: {}.", flag.value.describe());
    let _ = writeln!(document, "- Default: {}.", flag.default);
    let _ = writeln!(document, "- Read by: {}.", readers.join(", "));

    if let Some(condition) = flag.condition {
      let _ = writeln!(document, "- Only in: {condition}.");
    }
  }
}
