use serde::Serialize;

/// Support of a weapon for one addon kind (`ALife::EWeaponAddonStatus`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum WeaponAddonStatus {
  /// None fits (`eAddonDisabled`, 0).
  #[default]
  Disabled,
  /// Built in (`eAddonPermanent`, 1).
  Permanent,
  /// Fits when attached (`eAddonAttachable`, 2).
  Attachable,
}

impl WeaponAddonStatus {
  /// Returns the status of a config number; `None` for a number X-Ray does not define.
  pub fn from_number(number: i32) -> Option<Self> {
    match number {
      0 => Some(Self::Disabled),
      1 => Some(Self::Permanent),
      2 => Some(Self::Attachable),
      _ => None,
    }
  }

  /// Returns whether the weapon carries the addon, given its attached flag.
  pub fn is_fitted(self, is_attached: bool) -> bool {
    match self {
      Self::Disabled => false,
      Self::Permanent => true,
      Self::Attachable => is_attached,
    }
  }
}
