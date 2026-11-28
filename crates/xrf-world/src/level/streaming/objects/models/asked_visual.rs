use crate::level::streaming::objects::models::model_name::ModelName;

/// A visual asked to be read: its name and pose, and the flat colour its model is drawn in without textures, numbered
/// in the order the visuals were asked.
#[derive(Clone, Debug)]
pub(crate) struct AskedVisual {
  pub name: ModelName,
  pub color: u16,
}
