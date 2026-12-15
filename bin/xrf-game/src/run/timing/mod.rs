//! Main thread timing, kept on the main thread: each iteration's lap and parts, and the windows its costs and overlay
//! builds are kept in. The developer tools format it.

pub(crate) mod game_main_lap;
pub(crate) mod game_main_part;
pub(crate) mod game_main_times;
pub(crate) mod game_main_window;
