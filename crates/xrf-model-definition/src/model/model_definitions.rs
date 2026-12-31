use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_definition::{
  DefinitionIssue, DefinitionIssues, DefinitionKindParts, DefinitionLayer, DefinitionLocation, DefinitionSource,
  DefinitionTree, DefinitionTreeChecker,
};
use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_job::parallel::prelude::*;
use xrf_ltx_schema::LtxSchemaSet;
use xrf_vfs::{XrayAsset, XraySearch};

use crate::model::model_definition::ModelDefinition;
use crate::model::model_source::ModelSource;
use crate::schema::ModelSchemas;

/// Models that the definition files of a game declare.
#[derive(Clone, Debug, Default)]
pub struct ModelDefinitions {
  sources: BTreeMap<String, ModelSource>,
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
    found.sort();
    issues.append(found);

    Self {
      sources: tree
        .list_kind(ModelDefinition::KIND)
        .filter_map(|(name, entry)| Some((String::from(name), ModelSource::read(entry)?)))
        .collect(),
    }
  }

  /// Returns what the model called `name` is drawn from. [`crate::ModelName`] gives the name for a place.
  pub fn get(&self, name: &str) -> Option<&ModelSource> {
    self.sources.get(name)
  }
}
