use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};
use xrf_spawn::{AlifeClass, ClsId};

/// The sections a creature section names for its hits, and whether it is a monster's (`CSE_ALifeMonsterBase`, the
/// classes scripts serve as `se_monster`), whose hide every bullet meets.
pub(crate) struct CreatureSection<'f> {
  pub(crate) immunities: &'f str,
  /// Its `condition_sect`, else itself.
  pub(crate) condition: &'f str,
  pub(crate) damage: Option<&'f str>,
  pub(crate) is_monster: bool,
  /// Whether it is the actor's (`S_ACTOR`), whose condition X-Ray reads as `CActorCondition`.
  pub(crate) is_actor: bool,
  pub(crate) protections: Option<&'f str>,
}

impl<'f> CreatureSection<'f> {
  /// Returns what section `name` of `system` names; `None` for one naming no `immunities_sect`.
  pub(crate) fn find(system: &'f ConfigFile, name: &'f str) -> Option<Self> {
    // Only presence is asked here; the parts read later report what they miss.
    let mut ignored: ConfigIssues = ConfigIssues::default();
    let section: ConfigReader<'f, '_> = system.read_section(name, &mut ignored)?;

    let class: Option<ClsId> = section
      .get_text("class")
      .and_then(|class| ClsId::from_class_name(class.trim()));

    Some(Self {
      immunities: section.get_text("immunities_sect")?.trim(),
      condition: section.get_text("condition_sect").map_or(name, str::trim),
      damage: section.get_text("damage").map(str::trim),
      is_monster: class
        .as_ref()
        .is_some_and(|class| AlifeClass::from_cls_id(class) == AlifeClass::SeMonster),
      is_actor: class == Some(ClsId::SActor),
      protections: section.get_text("protections_sect").map(str::trim),
    })
  }
}
