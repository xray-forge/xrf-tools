use serde::{Deserialize, Serialize};

/// Evidence that decided a tree's engine.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum XrayEngineEvidence {
  /// The caller named the engine.
  Named,
  /// An extended engine launcher or renderer executable beside `fsgame.ltx`.
  ExtendedExecutables,
  /// The installation's fsgame file declares `$warfare_presets$`.
  ExtendedFsgame,
  /// `configs/environment/dynamic_weather_graphs.ltx` has a `[weather_cycles]` section.
  AtmosfearCycles,
  /// No sign of the extended engine was found.
  NoSigns,
}

impl XrayEngineEvidence {
  /// Returns a readable description of the evidence.
  pub const fn describe(self) -> &'static str {
    match self {
      Self::Named => "named",
      Self::ExtendedExecutables => "extended engine executables found",
      Self::ExtendedFsgame => "Warfare presets in fsgame.ltx found",
      Self::AtmosfearCycles => "Atmosfear weather cycles found",
      Self::NoSigns => "no extended engine signs",
    }
  }
}
