use serde::Serialize;
use xrf_collections::{BTreeMap, BTreeSet};
use xrf_error::XrfResult;
use xrf_model_xray_import::{ImportedModel, XrayModelImport};

use crate::import_xray::model_import_finding::ModelImportFinding;
use crate::import_xray::source_model::SourceModel;

/// Report of `model import-xray`.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ModelImportReport {
  /// Model files found under the input.
  pub(crate) checked: usize,
  /// Models written.
  pub(crate) imported: usize,
  /// Models among those written that take the glTF file of another, with other materials or the same.
  pub(crate) variants: usize,
  /// Files of the written models that were replaced or removed, and the models that take them and were not imported.
  pub(crate) outdated_variants: BTreeMap<String, Vec<String>>,
  /// Definitions in replaced or removed files of the written models that nothing wrote anew, as `rig.actors.guard`.
  pub(crate) dropped_definitions: Vec<String>,
  /// Textures the written models name, whether copied now or already in place.
  pub(crate) textures: usize,
  pub(crate) vertices: usize,
  pub(crate) triangles: usize,
  /// Rigs that the written models use. Models of one skeleton that play the same clips share one.
  pub(crate) rigs: usize,
  /// Files of user data, one for each written model that has any.
  pub(crate) user_data: usize,
  /// Hit shapes of the bones of the written models.
  pub(crate) shapes: usize,
  /// Models with hit shapes that were left out, and the bones they belong to.
  pub(crate) skipped_shapes: BTreeMap<String, Vec<String>>,
  /// Definitions of the models with bones whose mass and joint were left out, and those bones.
  pub(crate) skipped_joints: BTreeMap<String, Vec<String>>,
  /// Motion banks found under the input.
  pub(crate) checked_banks: usize,
  /// Motion banks written.
  pub(crate) imported_banks: usize,
  /// Files the motion banks were written as.
  pub(crate) clip_files: usize,
  /// Clips of the written motion banks, and of the models that hold their own.
  pub(crate) clips: usize,
  /// Files an earlier import wrote for these models and motion banks and this one did not, which were removed.
  pub(crate) removed: Vec<String>,
  /// Files with clips where a translation is not a number and was left out: the clips, and the bones it belongs to.
  pub(crate) skipped_translations: BTreeMap<String, BTreeMap<String, Vec<String>>>,
  /// Textures no searched root holds, by reference in lower case.
  pub(crate) missing_textures: BTreeSet<String>,
  /// Motion banks that models play and no searched root holds, by reference in lower case.
  pub(crate) missing_banks: BTreeSet<String>,
  /// Models with texture coordinates that were not numbers, which are now zero, and the vertices that had them.
  pub(crate) repaired: BTreeMap<String, usize>,
  /// Models and motion banks that were not imported, and directories that could not be read.
  pub(crate) findings: Vec<ModelImportFinding>,
}

impl ModelImportReport {
  /// Counts a written model, with what was left out of it or put right.
  ///
  /// # Errors
  ///
  /// Returns an error when the model has no place for its definitions.
  pub(crate) fn add_model(&mut self, model: ImportedModel, is_variant: bool) -> XrfResult {
    self.imported += 1;
    self.variants += usize::from(is_variant);
    self.vertices += model.vertices;
    self.triangles += model.triangles;
    self.shapes += model.shapes;
    self.clips += model.clip_set.map_or(0, |it| it.clips.len());
    self.missing_textures.extend(model.missing_textures);
    self.missing_banks.extend(model.missing_banks);

    if !model.skipped_joints.is_empty() {
      self.skipped_joints.insert(
        SourceModel::format_place(&XrayModelImport::name_definitions(&model.path)?),
        model.skipped_joints,
      );
    }

    // The file of a variant has the same, and is told of already.
    if is_variant {
      return Ok(());
    }

    let place: String = SourceModel::format_place(&model.path);

    if !model.skipped_shapes.is_empty() {
      self.skipped_shapes.insert(place.clone(), model.skipped_shapes);
    }

    if !model.skipped_translations.is_empty() {
      self
        .skipped_translations
        .insert(place.clone(), model.skipped_translations);
    }

    if model.repaired_vertices > 0 {
      self.repaired.insert(place, model.repaired_vertices);
    }

    Ok(())
  }
}
