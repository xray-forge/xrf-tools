use serde::{Deserialize, Serialize};
use xrf_renderer_contract::{RenderObjectLight, RenderObjectLook};

/// A look to start an icon from.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum IconPreset {
  /// The renderer's own: white light, under which a texture keeps its own colours.
  #[default]
  Neutral,
  /// An orange edge and richer colours, which set grey metal off and redden skin or cloth.
  Warm,
  /// Blackened metal and dark wood: the warm look under harder light, with a brighter edge, which would bleach anything
  /// pale.
  DarkMetal,
}

impl IconPreset {
  /// Every preset, in the order they are offered.
  pub const ALL: [Self; 3] = [Self::Neutral, Self::Warm, Self::DarkMetal];

  /// What a config calls it.
  pub const fn get_name(self) -> &'static str {
    match self {
      Self::Neutral => "neutral",
      Self::Warm => "warm",
      Self::DarkMetal => "dark_metal",
    }
  }

  /// What every view calls it.
  pub const fn get_label(self) -> &'static str {
    match self {
      Self::Neutral => "Neutral",
      Self::Warm => "Warm",
      Self::DarkMetal => "Dark metal",
    }
  }

  /// The look it starts from.
  pub fn get_look(self) -> RenderObjectLook {
    match self {
      Self::Neutral => RenderObjectLook::default(),
      Self::Warm => {
        let neutral: RenderObjectLook = RenderObjectLook::default();

        RenderObjectLook {
          rim: RenderObjectLight {
            color: [1.0, 0.7, 0.4],
            intensity: 2.4,
            ..neutral.rim
          },
          saturation: 1.35,
          ..neutral
        }
      }
      Self::DarkMetal => {
        let warm: RenderObjectLook = Self::Warm.get_look();

        RenderObjectLook {
          key: RenderObjectLight {
            intensity: 2.4,
            ..warm.key
          },
          rim: RenderObjectLight {
            intensity: 3.6,
            ..warm.rim
          },
          ambient_intensity: 1.0,
          contrast: 1.1,
          saturation: 1.25,
          ..warm
        }
      }
    }
  }
}
