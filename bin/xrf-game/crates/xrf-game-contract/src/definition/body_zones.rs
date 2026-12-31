use serde::Serialize;
use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_definition::{DefinitionLoader, DefinitionReference, DefinitionType};

use crate::definition::body_zone_definition::BodyZoneDefinition;
use crate::definition::body_zone_kind::BodyZoneKind;
use crate::definition::bone_group::BoneGroup;

/// Body zones that a tree defines, by name, read once at a game's start.
///
/// The definitions that name zones take their bones as they are read, so a hit asks for no zone.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct BodyZones {
  zones: BTreeMap<String, BodyZoneDefinition>,
}

impl BodyZones {
  /// Reads every zone of `loader`. A zone without bones is a failure.
  pub fn read(loader: &mut DefinitionLoader) -> Self {
    let zones: BTreeMap<String, BodyZoneDefinition> = loader.read();

    for (name, zone) in &zones {
      if zone.bones.is_empty() {
        loader.push_failure::<BodyZoneDefinition>(name, "bones", "is missing, so the zone covers no bone");
      }
    }

    Self { zones }
  }

  /// Adds the bones of its zones to each of `groups`, the numbered entries at `path` of the definition `name`.
  ///
  /// A group without bones is a failure, and so is a bone that an earlier group covers or that a group names twice,
  /// each told once a group. A bone that a group has from two zones, or from a zone and by name, is there once.
  pub fn fill<'a, T: DefinitionType>(
    &self,
    loader: &mut DefinitionLoader,
    name: &str,
    path: &str,
    groups: impl Iterator<Item = BoneGroup<'a>>,
  ) {
    let mut covered: BTreeSet<String> = BTreeSet::new();

    for (index, BoneGroup { zones, bones }) in groups.enumerate() {
      let field = |field: &str| format!("{path}.{}.{field}", index + 1);
      let mut own: BTreeSet<String> = BTreeSet::new();

      if zones.is_empty() && bones.is_empty() {
        loader.push_failure::<T>(
          name,
          &field("bones"),
          "is missing, and no zones are named, so it covers no bone",
        );
      }

      let repeated: Vec<&str> = bones
        .iter()
        .filter(|bone| {
          let bone_key: String = bone.to_ascii_lowercase();
          let is_covered: bool = covered.contains(&bone_key);

          !own.insert(bone_key) || is_covered
        })
        .map(String::as_str)
        .collect();

      if !repeated.is_empty() {
        loader.push_failure::<T>(
          name,
          &field("bones"),
          format!("covers '{}' again", repeated.join("', '")),
        );
      }

      for zone in zones {
        let added: Vec<&str> = self
          .list_bones(zone)
          .filter(|bone| own.insert(bone.to_ascii_lowercase()))
          .collect();
        let (repeated, added): (Vec<&str>, Vec<&str>) = added
          .into_iter()
          .partition(|bone| covered.contains(&bone.to_ascii_lowercase()));

        if !repeated.is_empty() {
          loader.push_failure::<T>(
            name,
            &field("zones"),
            format!(
              "covers '{}' of the zone '{}' again",
              repeated.join("', '"),
              zone.get_name()
            ),
          );
        }

        bones.extend(added.into_iter().map(String::from));
      }

      covered.extend(own);
    }
  }

  /// Returns every zone by name, with its bones.
  pub fn iter(&self) -> impl Iterator<Item = (&str, &[String])> {
    self
      .zones
      .iter()
      .map(|(name, zone)| (name.as_str(), zone.bones.as_slice()))
  }

  /// Returns the names of the zones that hold `bone`, in any case.
  pub fn list_of_bone(&self, bone: &str) -> impl Iterator<Item = &str> {
    self
      .zones
      .iter()
      .filter(move |(_, zone)| zone.bones.iter().any(|held| held.eq_ignore_ascii_case(bone)))
      .map(|(name, _)| name.as_str())
  }

  /// Returns the bones of `zone`. One that nothing declares has none, which the loader reports.
  fn list_bones(&self, zone: &DefinitionReference<BodyZoneKind>) -> impl Iterator<Item = &str> {
    self
      .zones
      .get(zone.get_name())
      .into_iter()
      .flat_map(|zone| zone.bones.iter().map(String::as_str))
  }
}
