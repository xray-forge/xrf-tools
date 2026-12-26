use std::cmp::Reverse;

use xrf_collections::{BTreeMap, BTreeSet};

use crate::creature::shared_definition::SharedDefinition;
use crate::creature::shared_group::SharedGroup;
use crate::import::definition_text::DefinitionText;

/// The definitions of one kind that creatures share, each kept once.
#[derive(Clone, Debug, Default)]
pub(crate) struct SharedDefinitions {
  groups: Vec<SharedGroup>,
}

impl SharedDefinitions {
  /// Gives creature `creature` its `definition`, which it would have take the name `name`. Returns its place, which
  /// [`write`](Self::write) returns the name of.
  pub(crate) fn add(&mut self, creature: &str, definition: SharedDefinition, name: Option<&str>) -> usize {
    let index: usize = self
      .groups
      .iter()
      .position(|group| group.definition == definition)
      .unwrap_or_else(|| {
        self.groups.push(SharedGroup {
          definition,
          first: String::from(creature),
          creatures: 0,
          names: BTreeMap::new(),
        });

        self.groups.len() - 1
      });
    let group: &mut SharedGroup = &mut self.groups[index];

    group.creatures += 1;

    if let Some(name) = name {
      *group.names.entry(String::from(name)).or_default() += 1;
    }

    index
  }

  /// Writes every definition to `text` as one of `kind` and returns their names in order.
  ///
  /// The one of the most creatures takes a name first. One whose name is taken goes by its first creature.
  pub(crate) fn write(&self, kind: &str, text: &mut DefinitionText) -> Vec<String> {
    let mut order: Vec<usize> = (0..self.groups.len()).collect();
    let mut names: Vec<String> = vec![String::new(); self.groups.len()];
    let mut taken: BTreeSet<String> = BTreeSet::new();

    order.sort_by_key(|index| Reverse(self.groups[*index].creatures));

    for index in order {
      let group: &SharedGroup = &self.groups[index];
      let shared: &str = group
        .get_shared_name()
        .filter(|name| !taken.contains(*name))
        .unwrap_or(&group.first);
      let mut name: String = String::from(shared);
      let mut count: usize = 1;

      while !taken.insert(name.clone()) {
        count += 1;
        name = format!("{shared}_{count}");
      }

      names[index] = name;
    }

    for (group, name) in self.groups.iter().zip(&names) {
      group.definition.write(&format!("{kind}.{name}"), text);
    }

    names
  }
}
