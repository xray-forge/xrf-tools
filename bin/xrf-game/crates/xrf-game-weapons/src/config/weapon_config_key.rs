use xrf_game_objects::EntityName;

/// Names the runtime values of one attack of a weapon, as the weapon has it with what is fitted in it.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct WeaponConfigKey {
  pub weapon: EntityName,
  /// Entity of the attachment that gives the weapon its second attack; `None` for a weapon with none, or with one
  /// built in.
  pub attachment: Option<EntityName>,
  /// Whether it is the second attack.
  pub is_secondary: bool,
}

impl WeaponConfigKey {
  /// Names the weapon's own attack with nothing fitted in it that has another.
  pub const fn new(weapon: EntityName) -> Self {
    Self {
      weapon,
      attachment: None,
      is_secondary: false,
    }
  }
}
