use serde::{Deserialize, Serialize};
use xrf_extension::XrayExtensionOf;
use xrf_fs::HostRelativePath;
use xrf_vfs::XrayLogicalPath;

use crate::rule::asset_refusal::AssetRefusal;

/// How a file of gamedata and its rawdata become each other. Every file is claimed by exactly one rule, by its form
/// alone, or refused by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssetRule {
  /// The same file on both sides: every kind no other rule has a source form for.
  Kept,
}

impl AssetRule {
  /// What the name of every record and provenance sidecar ends with.
  const RECORD_SUFFIX: &'static str = ".xrf.json";

  /// The extensions of the SDK's sources. They are no game files, and kept as if they were, a tree seeded today would
  /// change meaning the day a rule compiles them.
  const SOURCE_EXTENSIONS: [&'static str; 3] = ["object", "level", "part"];

  /// The rule's name, as a record's unit carries it.
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Kept => "kept",
    }
  }

  /// The version of what the rule makes of its inputs, raised with every change of it.
  pub const fn get_version(self) -> u32 {
    match self {
      Self::Kept => 1,
    }
  }

  /// The rule claiming the file at `path`, in gamedata and rawdata alike.
  ///
  /// # Errors
  ///
  /// Returns the refusal naming the file where no rule claims it, or no host could hold it under its name.
  pub fn claim(path: &XrayLogicalPath) -> Result<Self, AssetRefusal> {
    if path.file_name().ends_with(Self::RECORD_SUFFIX) {
      return Err(AssetRefusal::new(path, "it is a record of the tools, not a game file"));
    }

    if XrayExtensionOf::of(path.as_str())
      .as_str()
      .is_some_and(|extension| Self::SOURCE_EXTENSIONS.contains(&extension))
    {
      return Err(AssetRefusal::new(
        path,
        "it is an SDK source, which no rule compiles yet",
      ));
    }

    // The name comes from an archive or a tree of another host, and is to be written on this one.
    HostRelativePath::new_file(path.as_str(), "Asset")
      .map(|_| Self::Kept)
      .map_err(|error| AssetRefusal::new(path, error.to_string()))
  }
}
