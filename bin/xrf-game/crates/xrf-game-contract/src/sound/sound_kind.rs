use xrf_game_archive::Archived;

/// What a sound is, said by its maker, as X-Ray's `ESoundTypes` (`ai_sounds.h`) tells those who hear one. A firearm's
/// follow the types `CWeaponMagazined` gives its sounds; X-Ray reads a step's, a collision's and an item use's from the
/// sound file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub enum SoundKind {
  /// A foot meeting the ground, in a step, a jump or a landing (`SOUND_TYPE_MONSTER_STEP`).
  #[archived(tag = 0)]
  Step,
  /// A body striking a material hard (`SOUND_TYPE_WORLD_OBJECT_COLLIDING`).
  #[archived(tag = 1)]
  Collision,
  /// A firearm drawn (`SOUND_TYPE_ITEM_TAKING | SOUND_TYPE_WEAPON`).
  #[archived(tag = 2)]
  WeaponDraw,
  /// A firearm put away (`SOUND_TYPE_ITEM_HIDING | SOUND_TYPE_WEAPON`).
  #[archived(tag = 3)]
  WeaponHolster,
  /// A round fired (`SOUND_TYPE_WEAPON_SHOOTING`).
  #[archived(tag = 4)]
  WeaponShot,
  /// The trigger of an empty or jammed firearm (`SOUND_TYPE_WEAPON_EMPTY_CLICKING`).
  #[archived(tag = 5)]
  WeaponEmptyClick,
  /// A firearm handled: reloaded, opened, loaded, closed or its fire mode switched (`SOUND_TYPE_WEAPON_RECHARGING`).
  /// X-Ray marks a shotgun's added cartridge and close (`CWeaponShotgun`, `CWeaponAutomaticShotgun`) and a double
  /// barrel's single reload (`CWeaponBM16`) as shooting, which would make a reload gunfire to a listener.
  #[archived(tag = 6)]
  WeaponReload,
  /// An item used (`SOUND_TYPE_ITEM_USING`).
  #[archived(tag = 7)]
  ItemUse,
}
