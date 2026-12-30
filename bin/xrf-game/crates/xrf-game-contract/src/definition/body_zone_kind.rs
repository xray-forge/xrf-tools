use xrf_game_definition::DefinitionKind;

/// Kind of body zone definitions, which name the bones that armour and hits group.
#[derive(Clone, Copy, Debug)]
pub struct BodyZoneKind;

impl DefinitionKind for BodyZoneKind {
  const NAME: &'static str = "body_zone";
}
