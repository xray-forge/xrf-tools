use xrf_collections::BTreeSet;
use xrf_report::Finding;

use crate::verify::check::checked_model::CheckedModel;
use crate::verify::check::name_list::NameList;
use crate::verify::model_rule::ModelRule;

/// Check of the skeleton of a file against a rig.
pub(crate) struct SkeletonCheck;

impl SkeletonCheck {
  /// Reports the bones that the rig `name` lists and the file does not have.
  pub(crate) fn check_rig(model: &CheckedModel<'_>, name: &str, bones: &[&str], findings: &mut Vec<Finding>) {
    let present: BTreeSet<&str> = model.list_bones();
    let missing: Vec<String> = bones
      .iter()
      .filter(|it| !present.contains(*it))
      .map(|it| String::from(*it))
      .collect();

    if !missing.is_empty() {
      findings.push(ModelRule::MissingBone.report(format!(
        "it has no bones {}, which its rig {name} lists",
        NameList(&missing)
      )));
    }
  }
}
