use xrf_game_definition::DefinitionKind;

/// Definition kind of what an item does once it is fitted in a weapon.
#[derive(Clone, Copy, Debug)]
pub struct WeaponAttachmentKind;

impl DefinitionKind for WeaponAttachmentKind {
  const NAME: &'static str = "weapon_attachment";
}
