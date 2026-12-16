use std::time::Duration;

/// The frame a save takes as its thumbnail, made by a run that shows the game: called once the save was accepted, on
/// the save's thread, with the time left to wait for a frame drawn, it answers the frame as PNG, or why there is none.
pub type GameSaveFrame = Box<dyn FnOnce(Duration) -> Result<Vec<u8>, String> + Send>;
