use crate::tools::screenshot::game_screenshot_saved::GameScreenshotSaved;

/// Screenshot result from the writer, or immediate refusal: the written file, or the reason in words the console and
/// bridge show as is.
pub(crate) type GameScreenshotAnswer = Result<GameScreenshotSaved, String>;
