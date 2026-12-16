//! What only the tools read: the status, frame and weather readings the control endpoint answers, the presentation
//! status the readout and capture metadata render, and the state the tools draw into the view.

pub(crate) mod draw;
pub(crate) mod game_frame_reading;
pub(crate) mod game_frame_section;
pub(crate) mod presentation_status;
pub(crate) mod status;
pub(crate) mod weather;
