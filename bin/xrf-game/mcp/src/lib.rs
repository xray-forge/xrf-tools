#![doc = include_str!("../README.md")]

pub(crate) mod bridge;
pub(crate) mod endpoint;
pub(crate) mod server;
pub(crate) mod wire;

#[cfg(test)]
mod tests;

pub use crate::bridge::game_bridge::GameBridge;
pub use crate::bridge::game_bridge_build::GameBridgeBuild;
pub use crate::bridge::game_failure::GameFailure;
pub use crate::bridge::game_launch::GameLaunch;
pub use crate::bridge::game_launch_mode::GameLaunchMode;
pub use crate::bridge::game_launch_window_input::GameLaunchWindowInput;
pub use crate::bridge::log::game_logs::GameLogs;
pub use crate::endpoint::game_endpoint::GameEndpoint;
pub use crate::endpoint::game_endpoint_message::GameEndpointMessage;
pub use crate::server::mcp_server::McpServer;
pub use crate::wire::game_attach::GameAttach;
pub use crate::wire::game_capture_mode::GameCaptureMode;
pub use crate::wire::game_event::GameEvent;
pub use crate::wire::game_frame_section::GameFrameSection;
pub use crate::wire::game_input::GameInput;
pub use crate::wire::game_pose_camera::GamePoseCamera;
pub use crate::wire::game_read_subject::GameReadSubject;
pub use crate::wire::game_request::GameRequest;
pub use crate::wire::game_request_kind::GameRequestKind;
pub use crate::wire::game_response::GameResponse;
pub use crate::wire::game_wait_flow::GameWaitFlow;
pub use crate::wire::game_wait_request::GameWaitRequest;
pub use crate::wire::game_wait_until::GameWaitUntil;
