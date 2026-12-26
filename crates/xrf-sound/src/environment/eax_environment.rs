use serde::{Deserialize, Serialize};

/// EAX 2 room a sound environment was authored from, `EAX_ENVIRONMENT_*` (`sdk/include/eax/eax.h`), in EAX's numbering.
///
/// Only authoring uses it: the SDK's environment editor filled the reverb parameters from the room through the sound
/// card's EAX driver. The engine plays the twelve stored parameters and gives EAX its default room
/// (`CSoundRender_EffectsA_EAX::set_listener`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "u32", into = "u32")]
pub enum EaxEnvironment {
  Generic,
  PaddedCell,
  Room,
  Bathroom,
  LivingRoom,
  StoneRoom,
  Auditorium,
  ConcertHall,
  Cave,
  Arena,
  Hangar,
  CarpetedHallway,
  Hallway,
  StoneCorridor,
  Alley,
  Forest,
  City,
  Mountains,
  Quarry,
  Plain,
  ParkingLot,
  SewerPipe,
  Underwater,
  Drugged,
  Dizzy,
  Psychotic,
  /// Number EAX does not name, kept as read so it is written back unchanged.
  Unknown(u32),
}

impl EaxEnvironment {
  /// Every room EAX names, in EAX's numbering.
  pub const NAMED: [Self; 26] = [
    Self::Generic,
    Self::PaddedCell,
    Self::Room,
    Self::Bathroom,
    Self::LivingRoom,
    Self::StoneRoom,
    Self::Auditorium,
    Self::ConcertHall,
    Self::Cave,
    Self::Arena,
    Self::Hangar,
    Self::CarpetedHallway,
    Self::Hallway,
    Self::StoneCorridor,
    Self::Alley,
    Self::Forest,
    Self::City,
    Self::Mountains,
    Self::Quarry,
    Self::Plain,
    Self::ParkingLot,
    Self::SewerPipe,
    Self::Underwater,
    Self::Drugged,
    Self::Dizzy,
    Self::Psychotic,
  ];

  /// Returns the SDK's token for the room, `eax_environment` (`ShaderEditor/SHSoundEnvTools.cpp`), or the number of an
  /// unnamed one.
  pub fn label(self) -> String {
    String::from(match self {
      Self::Generic => "Generic",
      Self::PaddedCell => "Padded Cell",
      Self::Room => "Room",
      Self::Bathroom => "Bathroom",
      Self::LivingRoom => "Livingroom",
      Self::StoneRoom => "Stone Room",
      Self::Auditorium => "Auditorium",
      Self::ConcertHall => "Concert Hall",
      Self::Cave => "Cave",
      Self::Arena => "Arena",
      Self::Hangar => "Hangar",
      Self::CarpetedHallway => "Carpeted Hallway",
      Self::Hallway => "Hallway",
      Self::StoneCorridor => "Stone Corridor",
      Self::Alley => "Alley",
      Self::Forest => "Forest",
      Self::City => "City",
      Self::Mountains => "Mountains",
      Self::Quarry => "Quarry",
      Self::Plain => "Plain",
      Self::ParkingLot => "Parkinglot",
      Self::SewerPipe => "Sewer Pipe",
      Self::Underwater => "Under Water",
      Self::Drugged => "Drugged",
      Self::Dizzy => "Dizzy",
      Self::Psychotic => "Psychotic",
      Self::Unknown(number) => return number.to_string(),
    })
  }
}

impl Default for EaxEnvironment {
  /// Returns `EAXLISTENER_DEFAULTENVIRONMENT`, as `CSoundRender_Environment::set_default` sets it.
  fn default() -> Self {
    Self::Generic
  }
}

impl From<u32> for EaxEnvironment {
  fn from(number: u32) -> Self {
    usize::try_from(number)
      .ok()
      .and_then(|index| Self::NAMED.get(index).copied())
      .unwrap_or(Self::Unknown(number))
  }
}

impl From<EaxEnvironment> for u32 {
  fn from(environment: EaxEnvironment) -> Self {
    match environment {
      EaxEnvironment::Unknown(number) => number,
      named => EaxEnvironment::NAMED
        .iter()
        .position(|candidate| *candidate == named)
        .and_then(|index| Self::try_from(index).ok())
        .expect("every named room is in the numbering"),
    }
  }
}
