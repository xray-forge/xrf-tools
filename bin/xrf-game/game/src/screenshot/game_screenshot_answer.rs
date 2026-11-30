use crate::screenshot::game_screenshot_saved::GameScreenshotSaved;

/// What a screenshot asked of play comes to, answered by the writer or at once where it is refused: the file written,
/// or why none was, in words the console and the bridge show as they are.
pub(crate) type GameScreenshotAnswer = Result<GameScreenshotSaved, String>;
