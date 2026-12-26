use std::time::Duration;

use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Frame rate limits and presentation of a viewport.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderFrameRate {
  /// Most frames a second, up to `MOST`; `None` or 0 for no limit.
  ///
  /// Without a limit frames follow the display's refresh when `is_vsync` is on, and otherwise come as fast as they are
  /// drawn.
  #[setting(min = 0, max = RenderFrameRate::MOST, none = "no limit")]
  pub limit: Option<u32>,
  /// Most frames a second while the application is in the background, up to `MOST` and never above `limit`.
  ///
  /// `None` or 0 applies `limit` there too; settings stored without the field read as `None`.
  #[serde(default)]
  #[setting(min = 0, max = RenderFrameRate::MOST, none = "the foreground limit")]
  pub background_limit: Option<u32>,
  /// Whether a frame waits for the display's refresh, which also caps the frame rate at the refresh rate.
  pub is_vsync: bool,
}

impl RenderFrameRate {
  /// Highest limit in frames a second, the fastest refresh rate of displays.
  pub const MOST: u32 = 360;

  /// Returns the least time between two frames, or `None` without a limit.
  pub fn get_interval(self) -> Option<Duration> {
    self
      .limit
      .filter(|limit| *limit > 0)
      .map(|limit| Duration::from_secs_f64(1.0 / f64::from(limit)))
  }

  /// Returns the frame rate in force, which in the background is `background_limit` held to `limit`.
  pub fn get_applied(self, is_background: bool) -> Self {
    let Some(background) = self.background_limit.filter(|limit| is_background && *limit > 0) else {
      return self;
    };
    let limit: u32 = self
      .limit
      .filter(|limit| *limit > 0)
      .map_or(background, |limit| limit.min(background));

    Self {
      limit: Some(limit),
      ..self
    }
  }

  /// Returns the frame rate used while a loading view or cover hides the picture: `MOST`, whatever the limits.
  ///
  /// It lets the hidden frames settle sooner, yet stays bounded, as an opening level draws little each frame.
  pub fn get_covered(self) -> Self {
    Self {
      limit: Some(Self::MOST),
      background_limit: None,
      ..self
    }
  }
}

impl Default for RenderFrameRate {
  /// Returns the display's own refresh rate: vsync without a limit, in the background too.
  fn default() -> Self {
    Self {
      limit: None,
      background_limit: None,
      is_vsync: true,
    }
  }
}
