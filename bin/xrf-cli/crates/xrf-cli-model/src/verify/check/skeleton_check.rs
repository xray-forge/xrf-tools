use xrf_collections::BTreeSet;
use xrf_report::Finding;

use crate::verify::check::checked_model::CheckedModel;
use crate::verify::check::name_list::NameList;
use crate::verify::model_rule::ModelRule;

/// Check of the skeleton of a file against a rig.
pub(crate) struct SkeletonCheck;

impl SkeletonCheck {
  /// Reports the bones that the rig `name` lists and the file does not have, and those with a hit shape that the rig
  /// does not list. Case does not matter, as in the game.
  pub(crate) fn check_rig(model: &CheckedModel<'_>, name: &str, bones: &[&str], findings: &mut Vec<Finding>) {
    let present: BTreeSet<String> = model.list_bones().iter().map(|it| it.to_ascii_lowercase()).collect();
    let listed: BTreeSet<String> = bones.iter().map(|it| it.to_ascii_lowercase()).collect();
    let missing: Vec<String> = listed.difference(&present).cloned().collect();
    let unlisted: Vec<String> = model
      .list_struck_bones()
      .into_iter()
      .filter(|it| !listed.contains(&it.to_ascii_lowercase()))
      .map(String::from)
      .collect();

    if !missing.is_empty() {
      findings.push(ModelRule::MissingBone.report(format!(
        "it has no bones {}, which its rig {name} lists",
        NameList(&missing)
      )));
    }

    if !unlisted.is_empty() {
      findings.push(ModelRule::UnlistedBone.report(format!(
        "its rig {name} does not list the bones {}, which have hit shapes: they have no mass, surface or joint",
        NameList(&unlisted)
      )));
    }
  }
}
