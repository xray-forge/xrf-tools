use xrf_collections::{BTreeMap, BTreeSet, HashSet};
use xrf_report::Finding;

use crate::verify::check::checked_model::CheckedModel;
use crate::verify::check::name_list::NameList;
use crate::verify::model_rule::ModelRule;

/// Check of the skeleton of a file.
pub(crate) struct SkeletonCheck;

impl SkeletonCheck {
  /// Reports a second skeleton, which another model left open in the editor leaves.
  pub(crate) fn check(model: &CheckedModel<'_>, findings: &mut Vec<Finding>) {
    let mut seen: HashSet<usize> = HashSet::default();
    let mut tops: BTreeMap<usize, String> = BTreeMap::new();

    for skin in model.get_document().skins() {
      let bones: Vec<usize> = skin.joints().map(|it| it.index()).collect();

      // Several meshes on one skeleton have a skin each.
      if !bones.iter().any(|it| seen.contains(it)) {
        tops.extend(
          skin
            .joints()
            .next()
            .and_then(|it| model.find_top(&it))
            .map(|it| (it.index(), String::from(CheckedModel::get_name(&it)))),
        );
      }

      seen.extend(bones);
    }

    if tops.len() > 1 {
      findings.push(ModelRule::SeveralSkeletons.report(format!(
        "it holds {} skeletons: {}. Export one alone",
        tops.len(),
        NameList(&Vec::from_iter(tops.into_values()))
      )));
    }
  }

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
