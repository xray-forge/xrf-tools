use serde::Serialize;
use xrf_renderer_contract::RenderHelperIcon;

use crate::helpers::HelperColor;
use crate::objects::{LevelObjectGroup, LevelObjectKind};

/// Kind table row: the names, colour, icon and switches every view uses for a kind.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelObjectKindEntry {
  pub kind: LevelObjectKind,
  pub group: LevelObjectGroup,
  /// Name in files and on a command line, in kebab case.
  pub id: &'static str,
  /// Name in the interface.
  pub label: &'static str,
  /// Helper colour, `#rrggbb` sRGB.
  pub color: &'static str,
  /// Icon drawn at objects that have no shape of their own.
  pub icon: Option<RenderHelperIcon>,
  /// Camera distance in metres past which helpers fade out.
  pub draw_distance: f32,
  /// Whether objects have their own picture, toggled by the Visible switch.
  pub is_drawn: bool,
  /// Whether helpers are drawn by default.
  pub is_helped_by_default: bool,
}

impl LevelObjectKindEntry {
  /// Shared row of spawned visuals: drawn as a model, helper off by default.
  const SPAWNED: Self = Self {
    kind: LevelObjectKind::Props,
    group: LevelObjectGroup::Spawned,
    id: "",
    label: "",
    color: "",
    icon: None,
    draw_distance: 200.0,
    is_drawn: true,
    is_helped_by_default: false,
  };

  /// Shared row of characters: no picture, icon off by default.
  const CHARACTER: Self = Self {
    kind: LevelObjectKind::Actor,
    group: LevelObjectGroup::Characters,
    id: "",
    label: "",
    color: "",
    icon: None,
    draw_distance: 300.0,
    is_drawn: false,
    is_helped_by_default: false,
  };

  /// Shared row of logic volumes: no picture, outline drawn with helpers.
  const VOLUME: Self = Self {
    kind: LevelObjectKind::SmartTerrains,
    group: LevelObjectGroup::Volumes,
    id: "",
    label: "",
    color: "",
    icon: None,
    draw_distance: 250.0,
    is_drawn: false,
    is_helped_by_default: true,
  };

  /// Shared row of placements: no picture, helper off by default.
  const PLACEMENT: Self = Self {
    kind: LevelObjectKind::StaticParticles,
    group: LevelObjectGroup::Placements,
    id: "",
    label: "",
    color: "",
    icon: None,
    draw_distance: 150.0,
    is_drawn: false,
    is_helped_by_default: false,
  };

  /// Returns the colour as sRGB floats in `0..=1`; invalid channels read as zero.
  pub fn get_rgb(&self) -> [f32; 3] {
    HelperColor::parse_rgb(self.color)
  }
}

/// Every level object kind, in `LevelObjectKind` order.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const LEVEL_OBJECT_KINDS: &[LevelObjectKindEntry] = &[
  LevelObjectKindEntry {
    kind: LevelObjectKind::Props,
    id: "props",
    label: "Props",
    color: "#26a69a",
    ..LevelObjectKindEntry::SPAWNED
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::Items,
    id: "items",
    label: "Items",
    color: "#4db6ac",
    ..LevelObjectKindEntry::SPAWNED
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::Weapons,
    id: "weapons",
    label: "Weapons",
    color: "#00897b",
    ..LevelObjectKindEntry::SPAWNED
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::Lamps,
    id: "lamps",
    label: "Lamps",
    color: "#80cbc4",
    ..LevelObjectKindEntry::SPAWNED
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::Actor,
    id: "actor-start",
    label: "Actor start",
    color: "#f06292",
    icon: Some(RenderHelperIcon::ActorStart),
    ..LevelObjectKindEntry::CHARACTER
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::Stalkers,
    id: "stalkers",
    label: "Stalkers",
    color: "#e040fb",
    icon: Some(RenderHelperIcon::Stalker),
    ..LevelObjectKindEntry::CHARACTER
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::Creatures,
    id: "creatures",
    label: "Creatures",
    color: "#ab47bc",
    icon: Some(RenderHelperIcon::Creature),
    ..LevelObjectKindEntry::CHARACTER
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::Traders,
    id: "traders",
    label: "Traders",
    color: "#ce93d8",
    icon: Some(RenderHelperIcon::Trader),
    ..LevelObjectKindEntry::CHARACTER
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::Squads,
    id: "squads",
    label: "Squads",
    color: "#ba68c8",
    icon: Some(RenderHelperIcon::Squad),
    ..LevelObjectKindEntry::CHARACTER
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::SmartTerrains,
    id: "smart-terrains",
    label: "Smart terrains",
    color: "#ff9800",
    draw_distance: 600.0,
    ..LevelObjectKindEntry::VOLUME
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::Restrictors,
    id: "restrictors",
    label: "Restrictors",
    color: "#2196f3",
    ..LevelObjectKindEntry::VOLUME
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::Anomalies,
    id: "anomalies",
    label: "Anomalies",
    color: "#f44336",
    ..LevelObjectKindEntry::VOLUME
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::LevelChangers,
    id: "level-changers",
    label: "Level changers",
    color: "#4caf50",
    draw_distance: 600.0,
    ..LevelObjectKindEntry::VOLUME
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::Climbables,
    id: "ladders",
    label: "Ladders",
    color: "#a1887f",
    draw_distance: 150.0,
    ..LevelObjectKindEntry::VOLUME
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::SmartCovers,
    group: LevelObjectGroup::Covers,
    id: "smart-covers",
    label: "Smart covers",
    color: "#00bcd4",
    icon: Some(RenderHelperIcon::SmartCover),
    draw_distance: 150.0,
    is_drawn: false,
    is_helped_by_default: false,
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::Patrols,
    group: LevelObjectGroup::Paths,
    id: "patrols",
    label: "Patrols",
    color: "#ffeb3b",
    icon: Some(RenderHelperIcon::PatrolPoint),
    draw_distance: 250.0,
    is_drawn: false,
    is_helped_by_default: true,
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::GraphPoints,
    group: LevelObjectGroup::Navigation,
    id: "graph-points",
    label: "Graph points",
    color: "#e0e0e0",
    icon: Some(RenderHelperIcon::GraphPoint),
    draw_distance: 150.0,
    is_drawn: false,
    is_helped_by_default: false,
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::StaticParticles,
    id: "static-particles",
    label: "Static particles",
    color: "#b39ddb",
    icon: Some(RenderHelperIcon::Particles),
    ..LevelObjectKindEntry::PLACEMENT
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::StaticSounds,
    id: "static-sounds",
    label: "Static sounds",
    color: "#80deea",
    icon: Some(RenderHelperIcon::Sound),
    ..LevelObjectKindEntry::PLACEMENT
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::SoundEnvironments,
    id: "sound-environments",
    label: "Sound environments",
    color: "#4dd0e1",
    ..LevelObjectKindEntry::PLACEMENT
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::FogVolumes,
    id: "fog-volumes",
    label: "Fog volumes",
    color: "#9575cd",
    ..LevelObjectKindEntry::PLACEMENT
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::EnvModifiers,
    id: "weather-modifiers",
    label: "Weather modifiers",
    color: "#7e57c2",
    ..LevelObjectKindEntry::PLACEMENT
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::RespawnPoints,
    id: "respawn-points",
    label: "Respawn points",
    color: "#9fa8da",
    icon: Some(RenderHelperIcon::RespawnPoint),
    ..LevelObjectKindEntry::PLACEMENT
  },
  LevelObjectKindEntry {
    kind: LevelObjectKind::Lights,
    group: LevelObjectGroup::Lights,
    id: "lights",
    label: "Lights",
    color: "#fff3c4",
    icon: Some(RenderHelperIcon::Light),
    draw_distance: 200.0,
    is_drawn: false,
    is_helped_by_default: false,
  },
];

/// Helper kind bit of the sound emitter spheres, following those of the kind table.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const LEVEL_SOUND_EMITTERS_HELPER_KIND: u32 = LEVEL_OBJECT_KINDS.len() as u32;

// `RenderHelperOptions::kinds` holds one bit per kind; a kind past its width would never draw.
const _: () = assert!(LEVEL_SOUND_EMITTERS_HELPER_KIND < u32::BITS);
