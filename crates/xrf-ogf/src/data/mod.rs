//! Records the chunks are made of.

pub(crate) mod geometry;
pub(crate) mod lod;
pub(crate) mod ogf_collision_face;
pub(crate) mod ogf_model_type;
pub(crate) mod ogf_slide_window;
pub(crate) mod skeleton;

pub use ogf_collision_face::OgfCollisionFace;
pub use ogf_model_type::OgfModelType;
pub use ogf_slide_window::OgfSlideWindow;
