use xrf_collections::{BTreeMap, BTreeSet};
use xrf_definition::{DefinitionEntry, DefinitionEntryField, DefinitionKey};
use xrf_model_definition::{RigDefinition, RigJoint};
use xrf_report::Finding;

use crate::verify::check::name_list::NameList;
use crate::verify::definition_scope::DefinitionScope;
use crate::verify::model_definitions::ModelDefinitions;
use crate::verify::model_rule::ModelRule;

/// Check of what the lines of one rig say of each other, which no schema does.
pub(crate) struct RigCheck<'a> {
  pub(crate) key: &'a DefinitionKey,
  pub(crate) entry: &'a DefinitionEntry,
  pub(crate) scope: &'a DefinitionScope<'a>,
}

impl RigCheck<'_> {
  /// Reports the faults of the rig that are on a line of the scope.
  pub(crate) fn check(&self, findings: &mut Vec<Finding>) {
    self.check_masks(findings);
    self.check_limits(findings);
  }

  /// Reports bones of a mask that the rig does not list, and those that another mask has too. Case does not matter, as
  /// in the game.
  fn check_masks(&self, findings: &mut Vec<Finding>) {
    // The first mask with each bone.
    let mut masks: BTreeMap<String, (&str, &DefinitionEntryField)> = BTreeMap::new();

    for (mask, field) in self.entry.list_under(RigDefinition::MASKS) {
      let bones: BTreeSet<String> = self
        .entry
        .list_texts(&format!("{}.{mask}", RigDefinition::MASKS))
        .iter()
        .map(|it| it.to_ascii_lowercase())
        .collect();
      let missing: Vec<String> = bones
        .iter()
        .filter(|it| !self.entry.holds(&format!("{}.{it}", RigDefinition::BONES)))
        .cloned()
        .collect();
      let mut shared: BTreeMap<&str, (&DefinitionEntryField, Vec<String>)> = BTreeMap::new();

      for bone in bones {
        match masks.get(&bone).copied() {
          Some((other, line)) => shared.entry(other).or_insert((line, Vec::new())).1.push(bone),
          None => {
            masks.insert(bone, (mask, field));
          }
        }
      }

      if !missing.is_empty() {
        self.report(
          ModelRule::MissingBone,
          field,
          &format!("masks.{mask}: the rig lists no bones {}", NameList(&missing)),
          findings,
        );
      }

      for (other, (line, bones)) in shared {
        // Either line may be the one of the scope.
        let (field, mask, other) = if self.covers(field) {
          (field, mask, other)
        } else {
          (line, other, mask)
        };

        self.report(
          ModelRule::SharedBone,
          field,
          &format!("masks.{mask}: the mask {other} has the bones {} too", NameList(&bones)),
          findings,
        );
      }
    }
  }

  /// Reports limits of joints with the greatest value first, which the game leaves out.
  fn check_limits(&self, findings: &mut Vec<Finding>) {
    for (place, field) in self.entry.list_under(RigDefinition::BONES) {
      if !place.rsplit_once('.').is_some_and(|(_, name)| RigJoint::is_limit(name)) {
        continue;
      }

      let path: String = format!("{}.{place}", RigDefinition::BONES);
      // The schema reports what is no number.
      let numbers: Vec<f32> = self
        .entry
        .list_texts(&path)
        .iter()
        .map(|it| it.parse().ok())
        .collect::<Option<_>>()
        .unwrap_or_default();

      if let [minimum, maximum] = numbers[..]
        && minimum > maximum
      {
        self.report(
          ModelRule::JointLimit,
          field,
          &format!("{path}: the greatest comes first, so the game holds the joint still here"),
          findings,
        );
      }
    }
  }

  fn covers(&self, field: &DefinitionEntryField) -> bool {
    self.scope.covers(self.key, &field.location.file)
  }

  fn report(&self, rule: ModelRule, field: &DefinitionEntryField, message: &str, findings: &mut Vec<Finding>) {
    if self.covers(field) {
      findings.push(ModelDefinitions::locate(
        rule,
        &field.location,
        format!("[{}] {message}", self.key),
      ));
    }
  }
}
