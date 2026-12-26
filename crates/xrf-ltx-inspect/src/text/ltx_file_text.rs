use serde::Serialize;

/// Text of one config as lines, numbered as every other record numbers them.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxFileText {
  /// Engine identity of the config these lines came from.
  pub path: String,
  /// Every line of the file, index `n` holding line `n + 1`.
  pub lines: Vec<String>,
  /// Whether the lines came through the parser, which empties lines of only whitespace.
  ///
  /// Such lines may differ from the file's bytes. When false, the file did not parse and these are its raw lines.
  pub is_normalized: bool,
}
