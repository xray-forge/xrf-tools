use std::str::Split;

use serde_json::Value;
use xrf_renderer_contract::{
  RenderSettingField, RenderSettingNode, RenderSettingSchema, RenderSettings, RenderUpscalingSettings,
  RenderViewFeatures,
};

use crate::game_settings::GameSettings;

/// Settings group by the first path segment, so each game part applies only changes it reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GameSettingsGroup {
  /// Per-frame rendering (`render.`).
  Render,
  /// View features (`view.`).
  View,
  /// Scene resolution and upscaling (`upscaling.`).
  Upscaling,
  /// How the world plays (`world.`).
  World,
  /// Window (`window.`), applied only when it opens.
  Window,
  /// Input (`input.`): mouse sensitivity and bindings.
  Input,
  /// Audio volumes (`audio.`).
  Audio,
}

impl GameSettingsGroup {
  /// Returns the group of the setting at `path`; `None` when it names none.
  pub fn of_path(path: &str) -> Option<Self> {
    match path.split('.').next()? {
      "render" => Some(Self::Render),
      "view" => Some(Self::View),
      "upscaling" => Some(Self::Upscaling),
      "world" => Some(Self::World),
      "window" => Some(Self::Window),
      "input" => Some(Self::Input),
      "audio" => Some(Self::Audio),
      _ => None,
    }
  }

  /// Returns what the setting at dotted snake-case `path` takes as the renderer describes it, its choices spelled as
  /// the console and file write them; `None` for a path the renderer does not describe.
  pub fn describe_setting(path: &str) -> Option<RenderSettingField> {
    let mut segments: Split<'_, char> = path.split('.');
    let schema: RenderSettingNode = Self::of_path(segments.next()?)?.describe()?;
    let keys: Vec<String> = segments.map(GameSettings::format_camel_case).collect();
    let field: RenderSettingField = schema.find_field(keys.iter().map(String::as_str))?.clone();

    Some(match field {
      RenderSettingField::Choice { values } => RenderSettingField::Choice {
        values: values
          .into_iter()
          .map(|value| GameSettings::format_value(&Value::String(value)))
          .collect(),
      },
      other => other,
    })
  }

  /// Returns the renderer's description of the group's settings; `None` for a group it does not draw with.
  fn describe(self) -> Option<RenderSettingNode> {
    match self {
      Self::Render => Some(RenderSettings::describe()),
      Self::View => Some(RenderViewFeatures::describe()),
      Self::Upscaling => Some(RenderUpscalingSettings::describe()),
      Self::World | Self::Window | Self::Input | Self::Audio => None,
    }
  }
}
