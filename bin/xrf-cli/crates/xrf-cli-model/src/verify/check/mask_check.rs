use xrf_collections::BTreeSet;
use xrf_definition::{DefinitionEntry, DefinitionKey};
use xrf_model_definition::{ModelDefinition, RigDefinition};
use xrf_report::Finding;

use crate::verify::check::clip_set_use::ClipSetUse;
use crate::verify::check::name_list::NameList;
use crate::verify::check::scoped_lines::ScopedLines;
use crate::verify::definition_scope::DefinitionScope;
use crate::verify::model_definitions::ModelDefinitions;
use crate::verify::model_rig::ModelRig;
use crate::verify::model_rule::ModelRule;

/// Check that the rigs of the models that play a clip set have its masks.
pub(crate) struct MaskCheck<'a> {
  definitions: &'a ModelDefinitions,
  lines: ScopedLines<'a>,
}

impl<'a> MaskCheck<'a> {
  pub(crate) fn new(definitions: &'a ModelDefinitions, scope: &'a DefinitionScope<'a>) -> Self {
    Self {
      definitions,
      lines: ScopedLines::new(scope),
    }
  }

  /// Reports masks of the clip set `key` that the rig of one of `models`, which play it, does not have, when a line of
  /// any of the three is in scope. A model without a rig has none.
  pub(crate) fn check(
    &mut self,
    key: &DefinitionKey,
    entry: &'a DefinitionEntry,
    models: &[&str],
    findings: &mut Vec<Finding>,
  ) {
    let masks: BTreeSet<&str> = ClipSetUse::new(&key.name, entry).collect_field("mask");

    if masks.is_empty() {
      return;
    }

    let mut checked: BTreeSet<Option<&str>> = BTreeSet::new();

    for name in models {
      let model: DefinitionKey = DefinitionKey::new(ModelDefinition::KIND, name);
      let Some(player) = self.definitions.get_tree().get(&model) else {
        continue;
      };
      let rig: Option<ModelRig<'a>> = self.definitions.find_rig(player);
      let rig_name: Option<&str> = rig.map(|it| it.name);

      // The schema reports a rig that nothing declares.
      if checked.contains(&rig_name) || rig.is_none() && player.holds("rig") {
        continue;
      }

      let Some(location) = self
        .lines
        .find(key.clone(), entry)
        .or_else(|| self.lines.find(model, player))
        .or_else(|| {
          rig.and_then(|it| {
            self
              .lines
              .find(DefinitionKey::new(RigDefinition::KIND, it.name), it.entry)
          })
        })
      else {
        continue;
      };

      checked.insert(rig_name);

      let missing: Vec<String> = masks
        .iter()
        .filter(|mask| !rig.is_some_and(|it| it.entry.holds(&format!("{}.{mask}", RigDefinition::MASKS))))
        .map(|it| String::from(*it))
        .collect();

      if !missing.is_empty() {
        findings.push(ModelRule::MissingMask.report_at(
          location,
          match rig_name {
            Some(rig) => format!(
              "[{key}] mask: the rig {rig} of a model that plays it has no {}",
              NameList(&missing)
            ),
            None => format!(
              "[{key}] mask: the model {name} plays it and names no rig, which would have {}",
              NameList(&missing)
            ),
          },
        ));
      }
    }
  }
}
