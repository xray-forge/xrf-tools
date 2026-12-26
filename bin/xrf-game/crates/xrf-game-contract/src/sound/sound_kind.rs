use xrf_game_archive::Archived;

/// Kind of a sound, set by its maker, X-Ray's `ESoundTypes` (`ai_sounds.h`).
///
/// The kinds of a firearm follow the types `CWeaponMagazined` sets. X-Ray reads those of steps, collisions and item
/// uses from the sound file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub enum SoundKind {
  /// Foot meeting the ground in a step, a jump or a landing (`SOUND_TYPE_MONSTER_STEP`).
  #[archived(tag = 0)]
  Step,
  /// Body hitting a material hard (`SOUND_TYPE_WORLD_OBJECT_COLLIDING`).
  #[archived(tag = 1)]
  Collision,
  /// Firearm drawn (`SOUND_TYPE_ITEM_TAKING | SOUND_TYPE_WEAPON`).
  #[archived(tag = 2)]
  WeaponDraw,
  /// Firearm put away (`SOUND_TYPE_ITEM_HIDING | SOUND_TYPE_WEAPON`).
  #[archived(tag = 3)]
  WeaponHolster,
  /// Round fired (`SOUND_TYPE_WEAPON_SHOOTING`).
  #[archived(tag = 4)]
  WeaponShot,
  /// Trigger of an empty or jammed firearm (`SOUND_TYPE_WEAPON_EMPTY_CLICKING`).
  #[archived(tag = 5)]
  WeaponEmptyClick,
  /// Firearm reloaded, opened, loaded, closed or switched to another fire mode (`SOUND_TYPE_WEAPON_RECHARGING`).
  ///
  /// X-Ray marks a shotgun's added cartridge and close (`CWeaponShotgun`, `CWeaponAutomaticShotgun`) and a double
  /// barrel's single reload (`CWeaponBM16`) as shooting, so a listener would take the reload for gunfire.
  #[archived(tag = 6)]
  WeaponReload,
  /// Item used (`SOUND_TYPE_ITEM_USING`).
  #[archived(tag = 7)]
  ItemUse,
}
