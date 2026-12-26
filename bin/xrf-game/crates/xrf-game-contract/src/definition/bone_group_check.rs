use xrf_collections::BTreeSet;
use xrf_game_definition::{DefinitionLoader, DefinitionType};

/// Check that the numbered bone groups of a definition, such as armour plates, share no bone.
pub struct BoneGroupCheck<'a> {
  /// Name of the definition.
  pub name: &'a str,
  /// Path of the list of groups, such as `bullets.plates`.
  pub path: &'a str,
}

impl BoneGroupCheck<'_> {
  /// Reports a failure for each of `groups` without bones, and for each bone that an earlier group has.
  pub fn run<'b, T: DefinitionType>(&self, loader: &mut DefinitionLoader, groups: impl Iterator<Item = &'b [String]>) {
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
