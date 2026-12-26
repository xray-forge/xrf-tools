//! Level change of the running game: the level read on its own thread, then entered by the loop.

pub(crate) mod game_arrival;
pub(crate) mod game_travel;
pub(crate) mod game_travel_level;
pub(crate) mod game_travel_reader;
pub(crate) mod game_travel_request;
