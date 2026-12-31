use xrf_error::{XrfError, XrfResult};
use xrf_gltf::GltfFile;
use xrf_model_gltf_import::{GltfClipImport, GltfModelImport};
use xrf_report::Finding;

use crate::verify::model_rule::ModelRule;

/// Check that the game takes a file, by the reader that the game has.
pub(crate) struct RefusalCheck;

impl RefusalCheck {
  /// Reports everything that the game refuses the file for. One that is no model has clips alone to read.
  pub(crate) fn check(file: GltfFile, is_model: bool, findings: &mut Vec<Finding>) {
    match Self::list_errors(file, is_model) {
      Ok(errors) => findings.extend(errors.iter().map(Self::report)),
      Err(error) => findings.push(Self::report(&error)),
    }
  }

  fn list_errors(file: GltfFile, is_model: bool) -> XrfResult<Vec<XrfError>> {
    let mut errors: Vec<XrfError> = if is_model {
      GltfModelImport::new(&file)?.list_errors()
    } else {
      Vec::new()
    };

    errors.extend(GltfClipImport::list_errors(file)?);

    Ok(errors)
  }

  fn report(error: &XrfError) -> Finding {
    ModelRule::RefusedModel.report(match error {
      XrfError::Invalid { message } => message.clone(),
      _ => error.to_string(),
    })
  }
}
