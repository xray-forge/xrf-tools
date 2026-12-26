use crate::host::level::helpers::render_helper_object::RenderHelperObject;

/// Helpers of a level: editor-only pictures of objects that draw nothing themselves.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderLevelHelpers {
  pub objects: Vec<RenderHelperObject>,
}
