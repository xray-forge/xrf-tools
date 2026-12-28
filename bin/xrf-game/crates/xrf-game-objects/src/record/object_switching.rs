use xray_spawn::{AlifeClass, AlifeObject};
use xrf_game_serialization::StateSerialize;

/// Online and offline switching of an object, as `CSE_ALifeObject::can_switch_online` and `can_switch_offline` decide
/// it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, StateSerialize)]
pub enum ObjectSwitching {
  /// Online near the actor, offline far away: both flags set.
  #[state(tag = 0)]
  ByDistance,
  /// Always online: the offline flag is unset, or the class refuses offline (restrictors, breakables, climables, smart
  /// covers).
  ///
  /// Dead creatures and empty ammo boxes also stay online, by `ObjectRegistry::may_go_offline`.
  #[state(tag = 1)]
  AlwaysOnline,
  /// Always offline.
  #[state(tag = 2)]
  AlwaysOffline,
  /// Squad, switching with its members (`CSE_ALifeOnlineOfflineGroup`).
  #[state(tag = 3)]
  Group,
  /// Never switches, as a graph point.
  #[state(tag = 4)]
  Never,
}

impl ObjectSwitching {
  /// Bit of `flSwitchOnline`.
  const FLAG_ONLINE: u32 = 1 << 1;

  /// Bit of `flSwitchOffline`.
  const FLAG_OFFLINE: u32 = 1 << 2;

  /// Flags of objects created during play: all set, as the constructor of `CSE_ALifeObject` does.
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
      // `CSE_SmartCover` may go online and never offline, regardless of its flags.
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
