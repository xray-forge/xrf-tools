//! Trees read from text, of weapons with the parts `fire` and `sway` and effects with the part `changes`.

use crate::issue::definition_issues::DefinitionIssues;
use crate::names::definition_key::DefinitionKey;
use crate::names::definition_kind_parts::DefinitionKindParts;
use crate::source::definition_layer::DefinitionLayer;
use crate::source::definition_source::DefinitionSource;
use crate::tree::definition_tree::DefinitionTree;

/// Path of the first layer's file.
pub(crate) const BASE: &str = "base.ltx";

/// Path of the second layer's file.
pub(crate) const MOD: &str = "mod.ltx";

/// Rifle with no issue.
pub(crate) const RIFLE: &str = "\
[weapon.wpn_ak74]
hud_scale = 0.5

[weapon.wpn_ak74.fire]
rate = 570 ; rounds a minute
modes = single, automatic
";

/// Tree with the issues of its reading, by line.
pub(crate) struct Loaded {
  pub(crate) tree: DefinitionTree,
  pub(crate) issues: DefinitionIssues,
}

impl Loaded {
  /// Returns each issue as a line.
  pub(crate) fn lines(&self) -> Vec<String> {
    self.issues.iter().map(ToString::to_string).collect()
  }

  /// Returns the value and the line of the field at `path` of `key`, as they are written.
  pub(crate) fn find(&self, key: &DefinitionKey, path: &str) -> Option<(String, String)> {
    let field = self.tree.get(key)?.get_field(path)?;

    Some((field.value.to_string(), field.location.to_string()))
  }
}

/// Creates the key of the weapon `name`.
pub(crate) fn weapon(name: &str) -> DefinitionKey {
  DefinitionKey {
    kind: String::from("weapon"),
    name: String::from(name),
  }
}

/// Creates a layer of `files`, each a path and its text.
pub(crate) fn layer(files: &[(&str, &str)]) -> DefinitionLayer {
  DefinitionLayer {
    files: files
      .iter()
      .map(|(path, text)| DefinitionSource {
        path: String::from(*path),
        bytes: text.as_bytes().to_vec(),
      })
      .collect(),
  }
}

/// Reads `layers`.
pub(crate) fn load_layers(layers: &[DefinitionLayer]) -> Loaded {
  let parts: DefinitionKindParts = DefinitionKindParts::default()
    .with("weapon", ["fire", "sway"])
    .with("effect", ["changes"]);
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let tree: DefinitionTree = DefinitionTree::read(layers, &parts, &mut issues);

  issues.sort();

  Loaded { tree, issues }
}

/// Reads one base layer holding `text`.
pub(crate) fn load(text: &str) -> Loaded {
  load_layers(&[layer(&[(BASE, text)])])
}

/// Reads [`RIFLE`] and a mod layer holding `text`.
pub(crate) fn load_mod(text: &str) -> Loaded {
  load_layers(&[layer(&[(BASE, RIFLE)]), layer(&[(MOD, text)])])
}
