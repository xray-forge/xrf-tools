use std::path::PathBuf;

use xrf_game_movement::MovementCamera;
use xrf_game_presentation::{GameCameraReading, GameScreenshotKind, GameScreenshotSaved};

use crate::draw::game_draw_kind::GameDrawKind;
use crate::screenshot::game_screenshot_metadata::GameScreenshotMetadata;

/// Creates the metadata of a `kind` shot on `shore` at tick 597 with no frame reported: every field set, or null when
/// unknown.
pub(crate) fn screenshot_metadata(kind: GameScreenshotKind) -> GameScreenshotMetadata {
  GameScreenshotMetadata {
    kind: kind.get_name(),
    level: Some(String::from("shore")),
    taken_at_utc: String::from("2026-11-30T13:03:22.250Z"),
    game_absent: None,
    tick: Some(597),
    time_of_day: Some(String::from("09:00")),
    time_of_day_s: Some(32_400.0),
    time_factor: Some(10.0),
    game_elapsed_ms: Some(5_970),
    seed: Some(7),
    is_paused: Some(true),
    is_replaying: Some(false),
    weather_cycle: Some(String::from("w_clear1")),
    view: "free",
    camera: Some(GameCameraReading::of(&MovementCamera::default())),
    is_developer_layer_shown: kind.is_tools(),
    drawn: vec![GameDrawKind::Squads.get_name()],
    is_drawn_shown: kind.is_tools(),
    hud_hidden: Vec::new(),
    debug_view: "off",
    drawn_width_px: None,
    drawn_height_px: None,
    render_width_px: None,
    render_height_px: None,
    antialiasing: None,
    frame_report_absent: Some("the renderer reported no frame yet"),
    version: "0.1.0",
    build_profile: "debug",
  }
}

/// Creates a saved `kind` screenshot on `shore`, 3840 by 2160 pixels.
pub fn screenshot_saved(kind: GameScreenshotKind) -> GameScreenshotSaved {
  GameScreenshotSaved {
    path: PathBuf::from("screenshots").join("ss_2026-11-30_14-03-22_(shore).png"),
    width_px: 3840,
    height_px: 2160,
    size_bytes: 14_123_456,
    metadata: serde_json::to_value(screenshot_metadata(kind)).expect("the metadata as JSON"),
  }
}
