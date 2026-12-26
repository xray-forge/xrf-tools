use serde::Serialize;

/// Kind of problem a finding reports.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum EnvironmentRule {
  /// The engine refuses to load it, or loads it as something other than what is written.
  Engine,
  /// A section names another the engine cannot find.
  Reference,
  /// The engine loads it, but it is likely a mistake: a value the engine clamps or warns about with `! Invalid`, or
  /// uneven lists that it pairs item by item. Problems in a definition the engine never loads count here too.
  Convention,
}
