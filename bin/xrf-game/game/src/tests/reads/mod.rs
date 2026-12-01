//! Finding objects, going to them, posing from the console, and the player's movement as the status read tells it.

#[cfg(feature = "mcp")]
mod game_find_read;
mod game_goto;
#[cfg(feature = "mcp")]
mod game_movement_reading;
#[cfg(feature = "mcp")]
mod game_pose_line;
