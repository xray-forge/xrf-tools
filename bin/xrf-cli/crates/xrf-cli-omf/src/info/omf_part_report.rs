use serde::Serialize;
use xray_omf::OmfFile;

/// One skeleton part and the bones it drives.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OmfPartReport {
  bones: Vec<String>,
  name: String,
}

impl OmfPartReport {
  /// Lists every part the container's parameters declare, in their order.
  pub(crate) fn list(file: &OmfFile) -> Vec<Self> {
    file
      .bank
      .parts
      .iter()
      .map(|part| Self {
        bones: part.list_bone_names().map(String::from).collect(),
        name: part.name.clone(),
      })
      .collect()
  }
}
