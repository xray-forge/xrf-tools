use crate::screenshot::game_screenshot_saved::GameScreenshotSaved;

/// Result of a screenshot: the written file, or the reason there is none, which the console and the bridge show as is.
pub type GameScreenshotAnswer = Result<GameScreenshotSaved, String>;
