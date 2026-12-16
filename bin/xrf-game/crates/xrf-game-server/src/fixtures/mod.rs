//! Test helpers this crate's tests and a dependent crate's share, behind the `fixtures` feature: a test game run with
//! no window, the line it lends the server's commands, and the waits and read-backs of the lines they answer; a
//! server on a generated tree playing the test game, adopted with no spawn read; the save context of a test
//! session; and a short A-Life history.

pub mod fixture_alife_history;
pub mod fixture_game_server;
pub mod fixture_saves;
pub mod fixture_server;
