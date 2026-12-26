use xrf_collections::BTreeSet;
use xrf_game_definition::{DefinitionLoader, DefinitionType};

/// The check that the numbered groups of bones of a definition, such as the plates of armour, each cover bones no
/// other does.
pub(crate) struct BoneGroupCheck<'a> {
  /// The definition's name.
  pub(crate) name: &'a str,
  /// The list of groups, such as `bullets.plates`.
  pub(crate) path: &'a str,
}

impl BoneGroupCheck<'_> {
  /// Fails each of `groups` that covers no bone, and each bone a group before covers.
  pub(crate) fn run<'b, T: DefinitionType>(
    &self,
    loader: &mut DefinitionLoader,
    groups: impl Iterator<Item = &'b [String]>,
  ) {
    let mut covered: BTreeSet<String> = BTreeSet::new();

    for (index, bones) in groups.enumerate() {
      let field: String = format!("{}.{}.bones", self.path, index + 1);

      if bones.is_empty() {
        loader.push_failure::<T>(self.name, &field, "is missing, so it covers no bone");
      }

      for bone in bones {
        if !covered.insert(bone.to_ascii_lowercase()) {
          loader.push_failure::<T>(self.name, &field, format!("covers '{bone}' again"));
        }
      }
    }
  }
}
