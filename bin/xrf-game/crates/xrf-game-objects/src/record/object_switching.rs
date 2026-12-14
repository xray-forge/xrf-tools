use xrf_game_archive::Archived;
use xrf_spawn::{AlifeClass, AlifeObject};

/// Online and offline switching as X-Ray decides it (`CSE_ALifeObject::can_switch_online`, `can_switch_offline`, and
/// `CSE_ALifeDynamicObject`'s `try_switch_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub enum ObjectSwitching {
  /// Online near the actor, offline far away: both flags set.
  #[archived(tag = 0)]
  ByDistance,
  /// Always online: the offline flag is unset, or the class refuses offline (restrictors, breakables, climables, smart
  /// covers). Dead creatures and empty ammo boxes also stay online, read from their rows as they change.
  #[archived(tag = 1)]
  AlwaysOnline,
  /// Always offline.
  #[archived(tag = 2)]
  AlwaysOffline,
  /// Squad, switching with its members (`CSE_ALifeOnlineOfflineGroup`).
  #[archived(tag = 3)]
  Group,
  /// Never switches: a graph point.
  #[archived(tag = 4)]
  Never,
}

impl ObjectSwitching {
  /// `flSwitchOnline`.
  const FLAG_ONLINE: u32 = 1 << 1;

  /// `flSwitchOffline`.
  const FLAG_OFFLINE: u32 = 1 << 2;

  /// Flags of objects created during play: all set, as `CSE_ALifeObject`'s constructor does.
  pub const CREATED_FLAGS: u32 = u32::MAX;

  /// Returns a spawned object's switching from its class and flags.
  pub fn of_spawn(object: &AlifeObject) -> Self {
    match object.inherited.get_abstract() {
      Some(placed) => Self::of_class(object.inherited.get_class(), placed.flags),
      None => Self::Never,
    }
  }

  /// Returns the switching of `class` with `flags`.
  pub fn of_class(class: AlifeClass, flags: u32) -> Self {
    match class {
      AlifeClass::SimSquadScripted => return Self::Group,
      // `CSE_SmartCover` answers online yes and offline no, flags aside.
      AlifeClass::SeSmartCover => return Self::AlwaysOnline,
      _ => {}
    }

    let can_online: bool = flags & Self::FLAG_ONLINE != 0;
    let can_offline: bool = flags & Self::FLAG_OFFLINE != 0 && !Self::refuses_offline(class);

    match (can_online, can_offline) {
      (false, _) => Self::AlwaysOffline,
      (true, false) => Self::AlwaysOnline,
      (true, true) => Self::ByDistance,
    }
  }

  /// Returns whether `class` refuses offline regardless of flags: restrictors (zones, smart terrains, level changers),
  /// breakables and climables.
  fn refuses_offline(class: AlifeClass) -> bool {
    matches!(
      class,
      AlifeClass::CseAlifeSpaceRestrictor
        | AlifeClass::CseAlifeAnomalousZone
        | AlifeClass::CseAlifeTorridZone
        | AlifeClass::CseAlifeZoneVisual
        | AlifeClass::CseAlifeTeamBaseZone
        | AlifeClass::SeSmartTerrain
        | AlifeClass::ClearSkySeSmartTerrain
        | AlifeClass::SeLevelChanger
        | AlifeClass::CseAlifeObjectBreakable
        | AlifeClass::CseAlifeObjectClimable
    )
  }
}
