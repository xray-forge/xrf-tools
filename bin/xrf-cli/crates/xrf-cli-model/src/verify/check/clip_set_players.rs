use std::ops::Bound;

use xrf_collections::{BTreeSet, HashMap};
use xrf_definition::{DefinitionEntry, DefinitionTree};
use xrf_ltx::LtxValue;
use xrf_model_definition::{ClipSetDefinition, ModelDefinition};

/// Models by the clip sets that they play. A model may name one set, or the start of the names of several.
#[derive(Default)]
pub(crate) struct ClipSetPlayers<'a> {
  /// Names of the models that play each set, in order.
  models: HashMap<&'a str, Vec<&'a str>>,
  /// Names of clip sets that a model plays and nothing declares, by the model's.
  missing: HashMap<&'a str, Vec<String>>,
}

impl<'a> ClipSetPlayers<'a> {
  pub(crate) fn new(tree: &'a DefinitionTree) -> Self {
    let sets: BTreeSet<&str> = tree.list_kind(ClipSetDefinition::KIND).map(|(name, _)| name).collect();
    let mut players: Self = Self::default();

    for (model, entry) in tree.list_kind(ModelDefinition::KIND) {
      let mut played: BTreeSet<&str> = BTreeSet::new();

      for name in Self::list_played(entry) {
        let found: Vec<&str> = Self::find_sets(&sets, &name);

        if found.is_empty() {
          players.missing.entry(model).or_default().push(name);
        }

        played.extend(found);
      }

      for set in played {
        players.models.entry(set).or_default().push(model);
      }
    }

    players
  }

  /// Returns the names of the models that play the clip set `set`.
  pub(crate) fn list_models(&self, set: &str) -> &[&'a str] {
    self.models.get(set).map_or(&[], Vec::as_slice)
  }

  /// Returns the names of clip sets that `model` plays and nothing declares.
  pub(crate) fn list_missing(&self, model: &str) -> &[String] {
    self.missing.get(model).map_or(&[], Vec::as_slice)
  }

  /// Returns the sets that `name` stands for: the one of that name, and those whose names go on after a dot.
  fn find_sets(sets: &BTreeSet<&'a str>, name: &str) -> Vec<&'a str> {
    let start: String = format!("{name}.");

    sets
      .get(name)
      .into_iter()
      .chain(
        sets
          .range::<str, _>((Bound::Included(start.as_str()), Bound::Unbounded))
          .take_while(|it| it.starts_with(&start)),
      )
      .copied()
      .collect()
  }

  /// Returns the clip sets that a model names, in order.
  fn list_played(model: &DefinitionEntry) -> Vec<String> {
    model
      .get_field("clip_sets")
      .and_then(|it| it.value.to_items().ok().map(|it| it.into_owned()))
      .into_iter()
      .flatten()
      .filter_map(|it| match it {
        LtxValue::Text(text) => LtxValue::unquote_text(&text).ok().map(String::from),
        LtxValue::List(_) | LtxValue::Record(_) => None,
      })
      .collect()
  }
}
