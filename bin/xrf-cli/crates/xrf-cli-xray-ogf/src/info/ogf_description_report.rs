use serde::Serialize;
use xray_ogf::OgfDescriptionChunk;

/// Authors and tools of a visual, from its description chunk; times are Unix seconds.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OgfDescriptionReport {
  built_at: u64,
  convertor: String,
  created_at: u64,
  creator: String,
  edited_at: u64,
  editor: String,
  source_file: String,
}

impl OgfDescriptionReport {
  pub(crate) fn new(description: &OgfDescriptionChunk) -> Self {
    Self {
      built_at: description.built_at,
      convertor: description.convertor.clone(),
      created_at: description.created_at,
      creator: description.creator.clone(),
      edited_at: description.edited_at,
      editor: description.editor.clone(),
      source_file: description.source_file.clone(),
    }
  }
}
