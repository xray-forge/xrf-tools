use std::path::Path;

use xrf_collections::BTreeSet;
use xrf_definition::{
  DefinitionEntry, DefinitionIssues, DefinitionKey, DefinitionKindParts, DefinitionLayer, DefinitionSource,
  DefinitionTree, DefinitionTreeChecker,
};
use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_job::parallel::prelude::*;
use xrf_ltx_schema::LtxSchemaSet;
use xrf_model_definition::{ModelDefinition, ModelSchemas, RigDefinition};
use xrf_vfs::{XrayAsset, XrayMountMode, XraySearch, XraySearchPlan};

/// Definitions of models that are at a destination already, before an import replaces some of them.
pub(crate) struct StandingDefinitions {
  tree: DefinitionTree,
}

impl StandingDefinitions {
  /// Reads the model definitions of the tree at `destination`. What is wrong in them is for others to report.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory cannot be searched or a file cannot be read.
  pub(crate) fn read(destination: &Path) -> XrfResult<Self> {
    let search: XraySearch = XraySearchPlan::new()
      .with_root_mode("destination", destination, XrayMountMode::Directory)?
      .open()?
      .with_prefix(ModelSchemas::DIRECTORY)?;
    let mut assets: Vec<XrayAsset> = search.list_files();

    assets.retain(|it| it.get_logical_path().has_extension(XrayExtension::Ltx));

    let layer: DefinitionLayer = DefinitionLayer {
      files: assets
        .par_iter()
        .map(|asset| {
          Ok(DefinitionSource {
            path: asset.get_logical_path().as_str().replace('\\', "/"),
            bytes: search.read_asset(asset)?,
          })
        })
        .collect::<XrfResult<_>>()?,
    };
    let schemas: LtxSchemaSet = ModelSchemas::create();
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let mut tree: DefinitionTree = DefinitionTree::read(&[layer], &DefinitionKindParts::from(&schemas), &mut issues);

    DefinitionTreeChecker::check(&mut tree, &schemas, &mut issues);

    Ok(Self { tree })
  }

  /// Returns the models with their names.
  pub(crate) fn list_models(&self) -> impl Iterator<Item = (&str, &DefinitionEntry)> {
    self.tree.list_kind(ModelDefinition::KIND)
  }

  /// Returns the names of the rigs.
  pub(crate) fn list_rig_names(&self) -> impl Iterator<Item = &str> {
    self.tree.list_kind(RigDefinition::KIND).map(|(name, _)| name)
  }

  /// Returns the definitions that have their header in one of `files`, by their places in lower case.
  pub(crate) fn list_defined_in(&self, files: &BTreeSet<String>) -> Vec<DefinitionKey> {
    ModelSchemas::KINDS
      .into_iter()
      .flat_map(|kind| self.tree.list_kind(kind).map(move |(name, entry)| (kind, name, entry)))
      .filter(|(_, _, entry)| files.contains(&entry.get_location().file.to_lowercase()))
      .map(|(kind, name, _)| DefinitionKey::new(kind, name))
      .collect()
  }
}
