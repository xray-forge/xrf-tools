use std::str::Split;

use serde_json::Value;
use xrf_renderer_contract::{RenderSettings, RenderUpscalingSettings, RenderViewFeatures};
use xrf_setting_schema::{SettingField, SettingKind, SettingNode, SettingSchema};
use xrf_world::WorldSettings;

use crate::game_audio_settings::GameAudioSettings;
use crate::game_input_settings::GameInputSettings;
use crate::game_settings::GameSettings;
use crate::game_window_settings::GameWindowSettings;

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

  /// Returns what the setting at dotted snake-case `path` takes as its group's schema describes it, its choices spelled
  /// as the console and file write them; `None` for a path that names no described setting.
  pub fn describe_setting(path: &str) -> Option<SettingField> {
    let mut segments: Split<'_, char> = path.split('.');
    let schema: SettingNode = Self::of_path(segments.next()?)?.describe();
    let keys: Vec<String> = segments.map(GameSettings::format_camel_case).collect();
    let field: SettingField = schema.find_field(keys.iter().map(String::as_str))?.clone();
    let kind: SettingKind = match field.kind {
      SettingKind::Choice { values } => SettingKind::Choice {
        values: values
          .into_iter()
          .map(|value| GameSettings::format_value(&Value::String(value)))
          .collect(),
      },
      other => other,
    };

    Some(SettingField { kind, ..field })
  }

  /// Returns the schema of the group's settings, as the type holding them describes it.
  fn describe(self) -> SettingNode {
    match self {
      Self::Render => RenderSettings::describe(),
      Self::View => RenderViewFeatures::describe(),
      Self::Upscaling => RenderUpscalingSettings::describe(),
      Self::World => WorldSettings::describe(),
      Self::Window => GameWindowSettings::describe(),
      Self::Input => GameInputSettings::describe(),
      Self::Audio => GameAudioSettings::describe(),
    }
  }
}
