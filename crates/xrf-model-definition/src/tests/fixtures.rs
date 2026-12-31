use xrf_definition::{
  DefinitionIssues, DefinitionKindParts, DefinitionLayer, DefinitionSource, DefinitionTree, DefinitionTreeChecker,
};
use xrf_ltx_schema::LtxSchemaSet;

use crate::clip_set::clip_definition::ClipDefinition;
use crate::schema::ModelSchemas;
use crate::write::definition_text::DefinitionText;

/// Lists what the schemas say against `text`.
pub(crate) fn check(text: DefinitionText) -> Vec<String> {
  read_tree(text.into_string()).1
}

/// Reads `text`, and lists what the schemas say against it.
pub(crate) fn read_tree(text: String) -> (DefinitionTree, Vec<String>) {
  let schemas: LtxSchemaSet = ModelSchemas::create();
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let layer: DefinitionLayer = DefinitionLayer {
    files: vec![DefinitionSource {
      path: String::from("model.ltx"),
      bytes: text.into_bytes(),
    }],
  };
  let mut tree: DefinitionTree = DefinitionTree::read(&[layer], &DefinitionKindParts::from(&schemas), &mut issues);

  DefinitionTreeChecker::check(&mut tree, &schemas, &mut issues);

  (tree, issues.iter().map(ToString::to_string).collect())
}

/// Creates a clip that plays once at speed 1.
pub(crate) fn create_clip(name: &str) -> ClipDefinition {
  ClipDefinition {
    name: name.to_owned(),
    is_looped: false,
    speed: 1.0,
    blend_in: 1.0 / 3.0,
    blend_out: 1.0 / 3.0,
    is_idle: false,
    is_synchronized: false,
    has_root_motion: false,
    mask: None,
    layer: None,
    marks: Vec::new(),
  }
}
