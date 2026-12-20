use std::time::Duration;

use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// How often a viewport's frames are drawn and how they are presented.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderFrameRate {
  /// Frames a second drawn at most, up to `MOST`, or none (or zero) for no cap: presented at the display's refresh
  /// while `is_vsync`, and as fast as a frame is drawn otherwise.
  #[setting(min = 0, max = RenderFrameRate::MOST, none = "no limit")]
  pub limit: Option<u32>,
  /// Frames a second drawn at most while the application is in the background, up to `MOST` and never more than
  /// `limit`; none, or zero, draws by `limit` there too. Settings stored before it read as none.
  #[serde(default)]
  #[setting(min = 0, max = RenderFrameRate::MOST, none = "the foreground limit")]
  pub background_limit: Option<u32>,
  /// Whether a frame waits for a refresh of the display to be presented, which a faster limit stops at.
  pub is_vsync: bool,
}

impl RenderFrameRate {
  /// The most frames a second a limit takes, the fastest refresh displays have.
  pub const MOST: u32 = 360;

  /// The least time between two frames, or none for no cap; a cap of zero is none.
  pub fn get_interval(self) -> Option<Duration> {
    self
      .limit
      .filter(|limit| *limit > 0)
      .map(|limit| Duration::from_secs_f64(1.0 / f64::from(limit)))
  }

  /// The frame rate in force: in the background, its background limit where it has one, held beneath `limit`;
  /// otherwise this one.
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

  /// The frame rate frames are paced by while nobody sees their picture, a loading view or a cover hiding it: `MOST`,
  /// whatever the cap or the background limit, so the histories warming beneath reach their settled frames sooner, yet
  /// bounded, as a level opening beneath draws little each frame. Presented as this one.
  pub fn get_covered(self) -> Self {
    Self {
      limit: Some(Self::MOST),
      background_limit: None,
      ..self
    }
  }
}

impl Default for RenderFrameRate {
  /// The display's own refresh rate: no cap, presented at each refresh, in the background as well.
  fn default() -> Self {
    Self {
      limit: None,
      background_limit: None,
      is_vsync: true,
    }
  }
}
