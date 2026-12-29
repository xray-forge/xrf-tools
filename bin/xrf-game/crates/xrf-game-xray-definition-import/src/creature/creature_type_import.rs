use xray_spawn::AlifeClass;

/// Import of a creature's type from X-Ray's class.
pub(crate) struct CreatureTypeImport;

impl CreatureTypeImport {
  /// Returns the text of the type of creatures of `class`, or `None` for a class that is no creature's.
  pub(crate) const fn read(class: &AlifeClass) -> Option<&'static str> {
    match class {
      AlifeClass::SeActor | AlifeClass::ClearSkySeActor => Some("actor"),
      AlifeClass::SeStalker | AlifeClass::ClearSkySeStalker => Some("stalker"),
      AlifeClass::SeMonster | AlifeClass::ClearSkySeMonster => Some("monster"),
      AlifeClass::CseAlifeCreatureCrow => Some("critter"),
      AlifeClass::CseAlifeCreaturePhantom => Some("phantom"),
      _ => None,
    }
  }
}
