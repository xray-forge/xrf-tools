//! A level change of the running game on its own thread: the level read for the world and, when the game enters it,
//! its simulated part, with the parts a run showing the game reads beside it, then sent to the loop to enter.

pub(crate) mod game_arrival;
pub(crate) mod game_travel;
pub(crate) mod game_travel_level;
pub(crate) mod game_travel_request;
pub(crate) mod game_travelled;
