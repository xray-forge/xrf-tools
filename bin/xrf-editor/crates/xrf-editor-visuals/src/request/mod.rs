//! What the page sends the commands and routes that take more than they spell out.

mod visuals_capture_icon_request;
mod visuals_measure_model_request;

pub(crate) use visuals_capture_icon_request::VisualsCaptureIconRequest;
pub use visuals_measure_model_request::VisualsMeasureModelRequest;
