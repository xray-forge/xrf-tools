//! How a level's lightmapped faces are cut into charts and sized, as xrLC cuts and sizes them, the texels each
//! takes, and the points those are lit at.

pub(crate) mod light_chart;
pub(crate) mod light_chart_mask;
pub(crate) mod light_chart_scene;
pub(crate) mod light_chart_scene_points;
pub(crate) mod light_texel_point;
pub(crate) mod lightmap_orientation;
