use crate::manifest::extern_manifest::ExternManifest;
use crate::parse::parsed_extern::ParsedExtern;

/// Parsed manifest with its declarations' locations, which are not serialized.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedExternManifest {
  pub manifest: ExternManifest,
  pub parsed: Vec<ParsedExtern>,
}
