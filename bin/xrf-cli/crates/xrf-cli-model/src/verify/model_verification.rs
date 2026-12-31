use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_job::parallel::prelude::*;
use xrf_report::Finding;
use xrf_vfs::{XrayLogicalPath, XraySearch};

use crate::model_file::ModelFile;
use crate::model_search::ModelSearch;
use crate::model_tree::ModelTree;
use crate::verify::check::checked_model::CheckedModel;
use crate::verify::check::clip_check::ClipCheck;
use crate::verify::check::clip_set_use::ClipSetUse;
use crate::verify::check::material_check::MaterialCheck;
use crate::verify::check::refusal_check::RefusalCheck;
use crate::verify::check::remap_check::RemapCheck;
use crate::verify::check::skeleton_check::SkeletonCheck;
use crate::verify::model_definitions::ModelDefinitions;
use crate::verify::model_rule::ModelRule;

/// Check of the glTF files of one tree and of their definitions.
pub(crate) struct ModelVerification {
  pub(crate) files: usize,
  pub(crate) clips: usize,
  /// Definitions of models, several of which may share a file.
  pub(crate) models: usize,
  /// Findings of the files by place, then those of the definitions.
  pub(crate) findings: Vec<Finding>,
  pub(crate) duration: Duration,
}

impl ModelVerification {
  /// Checks the file at `source`, or every one below it. A definition file will do too, since a model may have no glTF
  /// file of its own. Definitions and textures that are not in its tree are taken from `roots`.
  ///
  /// # Errors
  ///
  /// Returns an error when there is no file to check, the files are of several trees, or a directory or a root does not
  /// read.
  pub(crate) fn run(source: &Path, roots: &[PathBuf]) -> XrfResult<Self> {
    let started: Instant = Instant::now();
    let tree: ModelTree = ModelTree::find_with(source, Some(XrayExtension::Ltx))?;
    let search: XraySearch = ModelSearch::open(Some(&tree.root), roots)?;
    let definitions: ModelDefinitions = ModelDefinitions::read(&tree.root, &search)?;
    let checked: Vec<Self> = tree
      .files
      .par_iter()
      .map(|it| Self::check_file(it, &definitions, &search))
      .collect();
    // Definitions of one file are beside it, and those of a directory anywhere below it.
    let scope: String = tree.scope.to_lowercase();
    let stem: Option<&str> = tree
      .is_file
      .then(|| scope.rsplit_once('.').map_or(scope.as_str(), |(stem, _)| stem));
    let is_wanted = |place: &str| {
      let place: String = place.to_lowercase();

      // Files of the further roots go by their whole path, and their faults are not the input's.
      !Path::new(&place).is_absolute()
        && match stem {
          Some(stem) => place.rsplit_once('.').is_some_and(|(it, _)| it == stem),
          None => Path::new(&place).starts_with(&scope),
        }
    };
    let mut verification: Self = Self {
      files: tree.files.len(),
      models: definitions
        .list_models()
        .filter(|(_, it)| is_wanted(&it.get_location().file))
        .count(),
      clips: checked.iter().map(|it| it.clips).sum(),
      findings: checked.into_iter().flat_map(|it| it.findings).collect(),
      duration: Duration::ZERO,
    };

    if tree.files.is_empty() && !definitions.has_file(is_wanted) {
      return Err(ModelTree::new_missing_error(source));
    }

    verification
      .findings
      .extend(definitions.list_issues(is_wanted).map(ModelRule::report_issue));
    definitions.check_places(is_wanted, &mut verification.findings);
    definitions.check_names(&search, is_wanted, &mut verification.findings);
    RemapCheck {
      search: &search,
      files: &tree.files,
    }
    .check(&definitions, is_wanted, &mut verification.findings);
    verification.duration = started.elapsed();

    Ok(verification)
  }

  /// Checks one file. What keeps it from being read is a finding too.
  fn check_file(file: &ModelFile, definitions: &ModelDefinitions, search: &XraySearch) -> Self {
    let place: &XrayLogicalPath = &file.place;
    let mut findings: Vec<Finding> = Vec::new();
    let mut clips: usize = 0;

    match CheckedModel::read(file) {
      Ok(model) => {
        let sets: Vec<ClipSetUse<'_>> = definitions.list_clip_sets(place);

        clips = model.get_document().animations().count();

        if sets.is_empty() && !definitions.has_model(place) {
          findings.push(ModelRule::Undescribed.report("no model and no clip set has it as its source"));
        }

        for (name, bones) in definitions.list_rigs(place) {
          SkeletonCheck::check_rig(&model, name, &bones, &mut findings);
        }

        if let Err(error) = MaterialCheck::check(&model, search, &mut findings) {
          findings.push(ModelRule::UnreadableFile.report(error.to_string()));
        }

        ClipCheck::check(&model, &sets, &mut findings);

        let is_model: bool = definitions.has_model(place) || model.get_document().meshes().len() > 0;

        RefusalCheck::check(model.file, is_model, &mut findings);
      }
      Err(error) => findings.push(ModelRule::UnreadableFile.report(error.to_string())),
    }

    let subject: String = file.format_place();

    Self {
      files: 1,
      clips,
      models: 0,
      findings: findings
        .into_iter()
        .map(|it| it.with_subject(Some(subject.clone())))
        .collect(),
      duration: Duration::ZERO,
    }
  }
}
