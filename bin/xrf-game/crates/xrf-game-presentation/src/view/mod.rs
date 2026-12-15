//! View target, the actor or a free camera, owned by presentation and separate from player control, the player's
//! control rotation the camera manager keeps, and the provider the world reads each frame's view from.

pub(crate) mod camera_effects;
pub(crate) mod game_camera_manager;
pub(crate) mod game_control_rotation;
pub(crate) mod game_cover;
pub(crate) mod game_drawn_camera;
pub(crate) mod game_free_flight;
pub(crate) mod game_view;
pub(crate) mod game_view_marks;
pub(crate) mod game_view_provider;
pub(crate) mod game_view_target;
