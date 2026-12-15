//! Presentation layers over the game: each takes input passed from above, updates once per frame and draws, run in
//! order by `GameLayers`.

pub(crate) mod game_extensions;
pub(crate) mod game_input_reply;
pub(crate) mod game_layer;
pub(crate) mod game_layer_context;
pub(crate) mod game_layers;
pub(crate) mod game_player_act;
pub(crate) mod game_player_held;
pub(crate) mod game_player_input;
pub(crate) mod game_player_layer;
pub(crate) mod game_player_sent;
pub(crate) mod game_player_situation;
pub(crate) mod game_player_taken;
