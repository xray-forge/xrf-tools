use xrf_collections::{BTreeMap, BTreeSet, HashSet};
use xrf_definition::{DefinitionEntry, DefinitionKey, DefinitionLocation};
use xrf_error::XrfResult;
use xrf_gltf::read_gltf_document;
use xrf_model_definition::ModelDefinition;
use xrf_model_gltf_import::GltfMaterialName;
use xrf_report::Finding;
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};

use crate::model_file::ModelFile;
use crate::model_material::ModelMaterial;
use crate::verify::check::remap_fault::RemapFault;
use crate::verify::definition_scope::DefinitionScope;
use crate::verify::model_definitions::ModelDefinitions;
use crate::verify::model_rule::ModelRule;

/// Check of the materials that models replace.
pub(crate) struct RemapCheck<'a> {
  pub(crate) search: &'a XraySearch,
  /// Files that are checked themselves.
  pub(crate) files: &'a [ModelFile],
}

impl RemapCheck<'_> {
  const FIELD: &'static str = "material_remaps";

  /// Reports materials that a model replaces and its file does not have, and those it draws instead that name no
  /// texture. Lines of `scope` count. A material that is missing counts too when the glTF file is checked.
  pub(crate) fn check(&self, definitions: &ModelDefinitions, scope: &DefinitionScope<'_>, findings: &mut Vec<Finding>) {
    let checked: HashSet<&XrayLogicalPath> = self.files.iter().map(|it| &it.place).collect();
    let mut known: BTreeMap<XrayLogicalPath, XrfResult<BTreeSet<String>>> = BTreeMap::new();

    for (name, entry) in definitions.list_models() {
      // One that is not there is reported already.
      let Some(source) = entry
        .get_text("source")
        .and_then(|it| self.search.find(it).ok().flatten())
      else {
        continue;
      };
      let key: DefinitionKey = DefinitionKey::new(ModelDefinition::KIND, name);
      let place: &XrayLogicalPath = source.get_logical_path();
      let is_checked: bool = checked.contains(place);

      for number in entry.list_numbers(Self::FIELD) {
        let path: String = format!("{}.{number}", Self::FIELD);
        let location: &DefinitionLocation = entry.locate(&path);
        let is_own: bool = scope.covers(&key, &location.file);
        let mut report = |rule: ModelRule, message: String| {
          findings.push(rule.report_at(location, format!("[{key}] {path}: {message}")));
        };

        if is_own && let Some(RemapFault { rule, message }) = self.find_fault(entry, &path) {
          report(rule, message);
        }

        if !is_own && !is_checked {
          continue;
        }

        let Some(from) = entry.get_text(&format!("{path}.from")) else {
          continue;
        };

        match known
          .entry(place.clone())
          .or_insert_with(|| self.read_materials(&source))
        {
          Ok(materials) if !materials.contains(from) => report(
            ModelRule::MissingMaterial,
            format!("{} has no material {from}", place.as_str()),
          ),
          Ok(_) => {}
          // The check of the file itself says so otherwise.
          Err(error) if !is_checked => report(
            ModelRule::UnreadableFile,
            format!("{} does not read: {error}", place.as_str()),
          ),
          Err(_) => {}
        }
      }
    }
  }

  /// Finds what is wrong with the material to draw. The schema reports one that is not written.
  fn find_fault(&self, entry: &DefinitionEntry, path: &str) -> Option<RemapFault> {
    let to: &str = entry.get_text(&format!("{path}.to"))?;

    match GltfMaterialName::find_texture(to) {
      None => Some(RemapFault {
        rule: ModelRule::UnknownMaterial,
        message: format!("{to} is not named <texture>\\<shader>"),
      }),
      Some(texture) if ModelMaterial::locate_texture(self.search, texture).is_none() => Some(RemapFault {
        rule: ModelRule::MissingTexture,
        message: format!("the texture {texture} is not found"),
      }),
      Some(_) => None,
    }
  }

  /// Reads the names of the materials of a glTF file, each also without a number that Blender may have added.
  fn read_materials(&self, file: &XrayAsset) -> XrfResult<BTreeSet<String>> {
    Ok(
      read_gltf_document(&self.search.read_asset(file)?)?
        .materials
        .into_iter()
        .filter_map(|it| it.name)
        .flat_map(|it| [String::from(GltfMaterialName::strip_copy_number(&it)), it])
        .collect(),
    )
  }
}
