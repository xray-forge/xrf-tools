//! The developer tools the game is assembled with: the control endpoint, panels and the menu bar, drawing and debug
//! views, timing, process memory, screenshots, the overlay's developer half and the reads only they answer. Outside
//! `tools/`, only `run/`, which assembles them (`GameTools`), names them: the game lends them its state through
//! `GameExtensions`, deferred console effects and its overlay's hooks (`GameOverlayTools`).

pub(crate) mod control;
pub(crate) mod devtools;
pub(crate) mod draw;
pub(crate) mod memory;
pub(crate) mod overlay;
pub(crate) mod read;
pub(crate) mod screenshot;
pub(crate) mod timing;
