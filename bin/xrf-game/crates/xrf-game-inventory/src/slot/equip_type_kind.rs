use xrf_game_definition::DefinitionKind;

/// Definition kind of equip types, which items have and slots take.
#[derive(Clone, Copy, Debug)]
pub struct EquipTypeKind;

impl DefinitionKind for EquipTypeKind {
  const NAME: &'static str = "equip_type";
}
