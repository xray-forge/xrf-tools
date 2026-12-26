//! Line protocol of one JSON object per line: requests with their arguments one way, answers and events the other.

pub(crate) mod arguments;
pub(crate) mod game_console_result;
pub(crate) mod game_describe_result;
pub(crate) mod game_error_code;
pub(crate) mod game_event;
pub(crate) mod game_line;
pub(crate) mod game_request;
pub(crate) mod game_request_kind;
pub(crate) mod game_response;
