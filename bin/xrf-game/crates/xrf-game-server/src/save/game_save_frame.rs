use std::time::Duration;

/// Function that returns the frame for a save's thumbnail as PNG, or the reason there is none. It is called on the
/// save's thread with the time left to wait for a drawn frame.
pub type GameSaveFrame = Box<dyn FnOnce(Duration) -> Result<Vec<u8>, String> + Send>;
