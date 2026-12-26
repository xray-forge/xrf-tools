//! Level as drawn by one viewport: `SceneView` composes the features' units (`SceneFeatures`, `ViewStages`) over a
//! scene and records their frame.
//!
//! It imports the scene and the features, and neither imports it; the data passed to units each frame is in
//! `feature/view/`.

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
