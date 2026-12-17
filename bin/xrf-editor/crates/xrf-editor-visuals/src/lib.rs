#![doc = include_str!("../README.md")]

mod browse;
mod commands;
mod icon;
pub mod ipc;
mod model;
pub mod plugin;
mod pose;
mod request;
mod routes;
#[cfg(test)]
mod tests;

pub use browse::VisualBrowses;
pub use icon::VisualIcon;
pub use model::{
  SelectedObject, SelectedObjectBone, SelectedObjectDescription, SelectedObjectProvenance, SelectedObjectSurface,
  SelectedVisual, SelectedVisualDescription, VisualModels, VisualRenderSource,
};
pub use pose::{PosedVisualMotion, VisualPoses};
pub use request::VisualsMeasureModelRequest;
