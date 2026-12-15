//! The developer tools the game is assembled with: the control endpoint, panels and the menu bar, drawing and debug
//! views, timing, process memory, screenshots and the reads only they answer. Outside `tools/`, only `run/`, which
//! assembles them (`GameTools`), and the overlay, which joins their drawer, readouts and panels to the player's
//! screens, name them: the game lends them its state through `GameExtensions` and deferred console effects.

pub(crate) mod control;
pub(crate) mod devtools;
pub(crate) mod draw;
pub(crate) mod memory;
pub(crate) mod read;
pub(crate) mod screenshot;
pub(crate) mod timing;
