//! The developer tools' screenshots: the taker of every shot play is asked for (`GameScreenshotTaker`), the single
//! writer thread, the job it runs, the PNG metadata read from where the game stands, and the file's name, directories
//! and encoding.

pub(crate) mod file;
pub(crate) mod game_screenshot_job;
pub(crate) mod game_screenshot_metadata;
pub(crate) mod game_screenshot_writer;
pub(crate) mod game_screenshots;
