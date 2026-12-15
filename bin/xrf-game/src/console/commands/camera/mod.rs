//! The camera group, declared, and its registrar: `camera free` flying a camera of its own, `camera goto` standing it
//! off an object, and `camera pose` standing the actor or the free camera, exposed to agents as the call `pose`, with
//! its typed answer and the pose it stands.

pub(crate) mod game_camera_commands;
pub(crate) mod game_camera_free_command;
pub(crate) mod game_camera_goto_command;
pub(crate) mod game_camera_pose;
pub(crate) mod game_camera_pose_answer;
pub(crate) mod game_camera_pose_command;
