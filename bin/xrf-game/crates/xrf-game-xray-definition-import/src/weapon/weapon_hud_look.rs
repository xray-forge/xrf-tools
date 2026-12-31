/// Look of a weapon in the player's hands. X-Ray has the motions of all three looks of a gun in one hud section, by the
/// ends of their keys, and here each is a hud of its own.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum WeaponHudLook {
  /// Of a gun without a grenade launcher.
  Bare,
  /// Of a gun with a launcher under its barrel, held by the gun's own grip.
  WithLauncher,
  /// Of the launcher, held to fire it.
  Launcher,
  /// Of a grenade or a bolt, which is thrown.
  Thrown,
  /// Of a knife, which strikes.
  Melee,
}

impl WeaponHudLook {
  /// Returns the name of the hud of this look, for the hud section of the definition name `hud`.
  pub(crate) fn get_name(self, hud: &str) -> String {
    match self {
      Self::Bare | Self::Thrown | Self::Melee => String::from(hud),
      Self::WithLauncher => format!("{hud}_with_launcher"),
      Self::Launcher => format!("{hud}_launcher"),
    }
  }
}
