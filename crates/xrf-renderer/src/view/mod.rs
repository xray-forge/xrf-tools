//! A level as one viewport draws it: `SceneView` composes the features' units (`SceneFeatures`, `ViewStages`) over the
//! scene it is given and records their frame. It imports the scene and the features; neither imports it, and what it
//! hands the units each frame is in `feature/view/`.

pub(crate) mod record;
pub(crate) mod scene_features;
pub(crate) mod scene_view;
pub(crate) mod view_audit;
pub(crate) mod view_id;
pub(crate) mod view_lens;
pub(crate) mod view_pick;
pub(crate) mod view_reports;
pub(crate) mod view_settle;
pub(crate) mod view_stages;
