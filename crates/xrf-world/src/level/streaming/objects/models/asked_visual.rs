use crate::level::streaming::objects::models::model_name::ModelName;

/// Requested visual: name, pose, and its untextured flat colour, numbered in request order.
#[derive(Clone, Debug)]
pub(crate) struct AskedVisual {
  pub name: ModelName,
  pub color: u16,
}
