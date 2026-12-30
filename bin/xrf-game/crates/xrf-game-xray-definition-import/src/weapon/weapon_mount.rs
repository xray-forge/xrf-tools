use xrf_weapon::WeaponAddonKind;

/// Place for an attachment that guns of the tree share, as they take the very same items.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct WeaponMount {
  /// Equip type of the items, which the slot is named after.
  pub(crate) equip_type: String,
  pub(crate) kind: WeaponAddonKind,
  /// Definition names of the items that fit, in the order of the first gun that takes them.
  pub(crate) items: Vec<String>,
}

impl WeaponMount {
  /// Returns the name of the slot that a gun has for it.
  pub(crate) fn get_slot(&self) -> String {
    format!("{}_mount", self.equip_type)
  }
}
