use std::sync::Arc;

use xrf_collections::{BTreeMap, HashSet};
use xrf_definition::{
  DefinitionEntry, DefinitionIssue, DefinitionIssues, DefinitionKey, DefinitionKindParts, DefinitionLayer,
  DefinitionLocation, DefinitionSource, DefinitionTree, DefinitionTreeChecker,
};
use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_job::parallel::prelude::*;
use xrf_ltx_schema::LtxSchemaSet;
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};

use crate::clip_set::clip_set_definition::ClipSetDefinition;
use crate::clip_set::clip_set_source::ClipSetSource;
use crate::model::model_definition::ModelDefinition;
use crate::model::model_source::ModelSource;
use crate::rig::rig_definition::RigDefinition;
use crate::schema::ModelSchemas;

/// Models that the definition files of a game declare, with their rigs and the clip sets they play.
#[derive(Clone, Debug, Default)]
pub struct ModelDefinitions {
  sources: BTreeMap<String, ModelSource>,
  clip_sets: BTreeMap<String, ClipSetSource>,
  rigs: BTreeMap<String, RigDefinition>,
}

impl ModelDefinitions {
  /// Reads the bytes of every definition file under [`ModelSchemas::DIRECTORY`], at any depth, as one layer. A file
  /// that cannot be read is added to `issues`, and the others still count.
  ///
  /// # Errors
  ///
  /// Returns an error when the search does not take the directory.
  pub fn read_layer(search: &XraySearch, issues: &mut DefinitionIssues) -> XrfResult<DefinitionLayer> {
    let search: XraySearch = search.clone().with_prefix(ModelSchemas::DIRECTORY)?;
    let mut assets: Vec<XrayAsset> = search.list_files();

    assets.retain(|asset| asset.get_logical_path().has_extension(XrayExtension::Ltx));

    // A file system notices an edit made by another program only in a file that it retains, so the text is retained.
    let texts: Vec<XrfResult<Arc<Vec<u8>>>> = assets.par_iter().map(|asset| search.read_parsed(asset, Ok)).collect();
    let mut files: Vec<DefinitionSource> = Vec::with_capacity(texts.len());

    for (asset, text) in assets.iter().zip(texts) {
      let path: &str = asset.get_logical_path().as_str();

      match text {
        Ok(text) => files.push(DefinitionSource {
          path: String::from(path),
          bytes: text.to_vec(),
        }),
        Err(error) => issues.push(DefinitionIssue::of_file(
          DefinitionLocation {
            file: path.into(),
            line: 1,
          },
          format!("the file cannot be read: {error}"),
        )),
      }
    }

    Ok(DefinitionLayer { files })
  }

  /// Reads the models of `layers`, starting with the base game's. Every problem is added to `issues`.
  pub fn read(layers: &[DefinitionLayer], issues: &mut DefinitionIssues) -> Self {
    let schemas: LtxSchemaSet = ModelSchemas::create();
    let mut found: DefinitionIssues = DefinitionIssues::default();
    let mut tree: DefinitionTree = DefinitionTree::read(layers, &DefinitionKindParts::from(&schemas), &mut found);

    DefinitionTreeChecker::check(&mut tree, &schemas, &mut found);

    let mut definitions: Self = Self {
      sources: Self::read_kind(&tree, ModelDefinition::KIND, |_, entry| ModelSource::read(entry)),
      clip_sets: Self::read_kind(&tree, ClipSetDefinition::KIND, ClipSetSource::read),
      rigs: Self::read_kind(&tree, RigDefinition::KIND, |_, entry| Some(RigDefinition::read(entry))),
    };

    definitions.divide_clips();

    // A set that seems missing may be in a file that does not read.
    if tree.is_complete() {
      definitions.check_played(&tree, &mut found);
    }

    found.sort();
    issues.append(found);

    definitions
  }

  /// Reads the definitions of `kind` in `tree` in parallel, by their names, without those `read` gives nothing for.
  fn read_kind<T: Send>(
    tree: &DefinitionTree,
    kind: &str,
    read: impl Fn(&str, &DefinitionEntry) -> Option<T> + Sync,
  ) -> BTreeMap<String, T> {
    tree
      .list_kind(kind)
      .collect::<Vec<(&str, &DefinitionEntry)>>()
      .into_par_iter()
      .filter_map(|(name, entry)| Some((String::from(name), read(name, entry)?)))
      .collect()
  }

  /// Tells each clip set which clips of its file are of another, by the longest prefix.
  fn divide_clips(&mut self) {
    let find_file = |set: &ClipSetSource| XrayLogicalPath::new(&set.path).ok();
    let mut prefixes: BTreeMap<XrayLogicalPath, Vec<String>> = BTreeMap::new();

    for set in self.clip_sets.values() {
      if let Some(file) = find_file(set) {
        prefixes.entry(file).or_default().push(set.prefix.clone());
      }
    }

    for set in self.clip_sets.values_mut() {
      set.inner_prefixes = find_file(set)
        .and_then(|it| prefixes.get(&it))
        .into_iter()
        .flatten()
        .filter(|it| it.len() > set.prefix.len() && it.starts_with(&set.prefix))
        .cloned()
        .collect();
    }
  }

  /// Warns of each name in the `clip_sets` of a model that stands for no set, so that nothing plays by it.
  fn check_played(&self, tree: &DefinitionTree, issues: &mut DefinitionIssues) {
    for (name, entry) in tree.list_kind(ModelDefinition::KIND) {
      for group in entry.list_texts("clip_sets") {
        if self.list_clip_sets(std::slice::from_ref(&group)).is_empty() {
          issues.push(
            DefinitionIssue::of_field(
              entry.locate("clip_sets"),
              &DefinitionKey {
                kind: String::from(ModelDefinition::KIND),
                name: String::from(name),
              },
              "clip_sets",
              format!("no clip set is named '{group}', nor starts with it"),
            )
            .into_warning(),
          );
        }
      }
    }
  }

  /// Returns what the model called `name` is drawn from. [`crate::ModelName`] gives the name for a place.
  pub fn get(&self, name: &str) -> Option<&ModelSource> {
    self.sources.get(name)
  }

  /// Lists the clip sets that `groups` stand for, as a model names them, each once where it comes first. Those of one
  /// group are in the order of their names.
  pub fn list_clip_sets(&self, groups: &[String]) -> Vec<&ClipSetSource> {
    let mut names: HashSet<&str> = HashSet::default();

    groups
      .iter()
      .flat_map(|group| {
        self
          .clip_sets
          .range(group.clone()..)
          .map(|(_, set)| set)
          .take_while(move |set| set.name.starts_with(group.as_str()))
          .filter(move |set| ClipSetDefinition::is_in_group(&set.name, group))
      })
      .filter(|set| names.insert(&set.name))
      .collect()
  }

  /// Returns the rig called `name`.
  pub fn get_rig(&self, name: &str) -> Option<&RigDefinition> {
    self.rigs.get(name)
  }
}
