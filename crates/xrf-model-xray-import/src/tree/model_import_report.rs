use std::path::Path;

use serde::Serialize;
use xrf_collections::{BTreeMap, BTreeSet};
use xrf_error::XrfResult;
use xrf_fs::format_path;

use crate::imported_model::ImportedModel;
use crate::tree::model_import_finding::ModelImportFinding;
use crate::tree::source_model::SourceModel;
use crate::xray_model_import::XrayModelImport;

/// Result of an import of a tree's models and motion banks: what it wrote, and what it could not take over.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelImportReport {
  /// Model files given to the import.
  pub checked: usize,
  /// Models written.
  pub imported: usize,
  /// Models among those written that take the glTF file of another, with other materials or the same.
  pub variants: usize,
  /// Files of the written models that were replaced or removed, and the models that take them and were not imported.
  pub outdated_variants: BTreeMap<String, Vec<String>>,
  /// Definitions in replaced or removed files of the written models that nothing wrote anew, as `rig.actors.guard`.
  pub dropped_definitions: Vec<String>,
  /// Textures the written models name, whether copied or not.
  pub textures: usize,
  pub vertices: usize,
  pub triangles: usize,
  /// Rigs that the written models use. Models of one skeleton that play the same clips share one.
  pub rigs: usize,
  /// Files of user data, one for each written model that has any.
  pub user_data: usize,
  /// Hit shapes of the bones of the written models.
  pub shapes: usize,
  /// Models with hit shapes that were left out, and the bones they belong to.
  pub skipped_shapes: BTreeMap<String, Vec<String>>,
  /// Definitions of the models with bones whose mass and joint were left out, and those bones.
  pub skipped_joints: BTreeMap<String, Vec<String>>,
  /// Motion banks given to the import.
  pub checked_banks: usize,
  /// Motion banks written.
  pub imported_banks: usize,
  /// Files the motion banks were written as.
  pub clip_files: usize,
  /// Clips of the written motion banks, and of the models that hold their own.
  pub clips: usize,
  /// Files an earlier import wrote for these models and motion banks and this one did not, which were removed.
  pub removed: Vec<String>,
  /// Files with clips where a translation is not a number and was left out: the clips, and the bones it belongs to.
  pub skipped_translations: BTreeMap<String, BTreeMap<String, Vec<String>>>,
  /// Textures no searched root holds, by reference in lower case.
  pub missing_textures: BTreeSet<String>,
  /// Motion banks that models play and no searched root holds, by reference in lower case.
  pub missing_banks: BTreeSet<String>,
  /// Files that models use and that were found and do not read, and why: motion banks, and lists of partitions.
  pub unread_files: BTreeMap<String, String>,
  /// Models with vertices whose texture coordinates were not numbers and are now zero, or that had no normal and take
  /// that of their triangles, and how many of them.
  pub repaired: BTreeMap<String, usize>,
  /// Models and motion banks that were not imported, and directories that could not be read.
  pub findings: Vec<ModelImportFinding>,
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
    self.unread_files.extend(
      model
        .unread_files
        .into_iter()
        .map(|(file, reason)| (SourceModel::format_place(&file), reason)),
    );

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

  /// Tells of everything that was left out or put right, and of what the import made stale, a line each. Those of
  /// [`Self::findings`] are not among them.
  pub fn list_warnings(&self) -> Vec<String> {
    let repaired = self.repaired.iter().map(|(model, vertices)| {
      format!(
        "{model}: {vertices} vertices had texture coordinates that are not numbers, now zero, or no normal, now that \
         of their triangles or straight up"
      )
    });
    let shapes = self.skipped_shapes.iter().map(|(model, bones)| {
      format!(
        "{model}: hit shapes left out, as their kind is unknown or their numbers describe no shape: {}",
        bones.join(", ")
      )
    });
    let joints = self.skipped_joints.iter().map(|(definitions, bones)| {
      format!(
        "{definitions}: masses and joints left out, as their kind is unknown or they are not numbers: {}",
        bones.join(", ")
      )
    });
    let translations = self
      .skipped_translations
      .iter()
      .flat_map(|(file, clips)| clips.iter().map(move |(clip, bones)| (file, clip, bones)))
      .map(|(file, clip, bones)| {
        format!(
          "{file}: translations in {clip} are not numbers, so these bones stay where their bind pose has them: {}",
          bones.join(", ")
        )
      });
    let outdated = self.outdated_variants.iter().map(|(file, models)| {
      format!(
        "{file} was replaced or removed, and these models take it but were not imported again: {}",
        models.join(", ")
      )
    });
    let dropped = (!self.dropped_definitions.is_empty()).then(|| {
      format!(
        "These definitions were in files that were replaced or removed, and are gone: {}",
        self.dropped_definitions.join(", ")
      )
    });

    repaired
      .chain(shapes)
      .chain(joints)
      .chain(translations)
      .chain(outdated)
      .chain(dropped)
      .chain(
        self
          .missing_textures
          .iter()
          .map(|it| format!("Texture not found: {it}")),
      )
      .chain(
        self
          .missing_banks
          .iter()
          .map(|it| format!("Motion bank not found: {it}")),
      )
      .chain(
        self
          .unread_files
          .iter()
          .map(|(file, reason)| format!("{file} does not read, so the partitions it has were left out: {reason}")),
      )
      .collect()
  }

  /// Tells what was written into `destination`, and each file that was removed there, a line each.
  pub fn list_results(&self, destination: &Path) -> Vec<String> {
    let models: String = format!(
      "Imported {} of {} model(s) into {}: {} vertices, {} triangles, {} rig(s), {} hit shape(s), {} texture(s), {} not found",
      self.imported,
      self.checked,
      format_path(destination),
      self.vertices,
      self.triangles,
      self.rigs,
      self.shapes,
      self.textures,
      self.missing_textures.len()
    );
    let variants: Option<String> = (self.variants > 0).then(|| {
      format!(
        "{} of them are variants, which take the glTF file of another model",
        self.variants
      )
    });
    let banks: Option<String> = (self.checked_banks > 0 || self.clips > 0).then(|| {
      format!(
        "Imported {} of {} motion bank(s) as {} file(s); {} clip(s) with those that models hold",
        self.imported_banks, self.checked_banks, self.clip_files, self.clips
      )
    });

    std::iter::once(models)
      .chain(variants)
      .chain(banks)
      .chain(
        self
          .removed
          .iter()
          .map(|it| format!("Removed {it}, which this import does not write")),
      )
      .collect()
  }
}
