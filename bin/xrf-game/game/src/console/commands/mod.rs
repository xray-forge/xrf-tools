//! The game's own console commands, one registrar a system, each putting its commands into the console's registry as
//! the console is made, as each system registers its hook points at a game's start.

pub(crate) mod game_alife_commands;
pub(crate) mod game_camera_commands;
pub(crate) mod game_draw_commands;
pub(crate) mod game_input_commands;
pub(crate) mod game_log_commands;
pub(crate) mod game_loop_commands;
pub(crate) mod game_main_commands;
pub(crate) mod game_movement_commands;
pub(crate) mod game_music_commands;
pub(crate) mod game_pace_commands;
pub(crate) mod game_panel_commands;
pub(crate) mod game_play_commands;
pub(crate) mod game_render_commands;
pub(crate) mod game_screenshot_commands;
pub(crate) mod game_settings_commands;
pub(crate) mod game_time_commands;
pub(crate) mod game_weather_commands;
