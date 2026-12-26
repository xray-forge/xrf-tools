use serde::{Deserialize, Serialize};
use xrf_renderer_contract::{RenderObjectLight, RenderObjectLook};

/// Look that an icon starts from.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum IconPreset {
  /// The renderer's default: white light, which keeps the colours of the textures.
  #[default]
  Neutral,
  /// Orange rim light and richer colours. It suits grey metal, but reddens skin and cloth.
  Warm,
  /// Warm look with stronger light and a brighter rim, for blackened metal and dark wood. It bleaches pale models.
  DarkMetal,
}

impl IconPreset {
  /// Every preset, in the order offered.
  pub const ALL: [Self; 3] = [Self::Neutral, Self::Warm, Self::DarkMetal];

  /// Returns the preset's name in configs.
  pub const fn get_name(self) -> &'static str {
    match self {
      Self::Neutral => "neutral",
      Self::Warm => "warm",
      Self::DarkMetal => "dark_metal",
    }
  }

  /// Returns the preset's label in user interfaces.
  pub const fn get_label(self) -> &'static str {
    match self {
      Self::Neutral => "Neutral",
      Self::Warm => "Warm",
      Self::DarkMetal => "Dark metal",
    }
  }

  /// Returns the look of the preset.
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
