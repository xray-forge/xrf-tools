//! Annotations of a level map: the level's objects of the kinds asked for, drawn as an SVG over the map.

mod annotation_canvas;
mod annotation_destination;
mod annotation_link;
mod annotation_marker;
mod annotation_outline;
mod annotation_patrol;
mod annotation_pen;
mod annotation_picture;
mod annotation_point;
mod annotation_volume;
mod level_annotations;

pub use annotation_canvas::AnnotationCanvas;
pub(crate) use annotation_destination::AnnotationDestination;
pub(crate) use annotation_link::AnnotationLink;
pub(crate) use annotation_marker::AnnotationMarker;
pub(crate) use annotation_outline::AnnotationOutline;
pub(crate) use annotation_patrol::AnnotationPatrol;
pub(crate) use annotation_pen::AnnotationPen;
pub use annotation_picture::AnnotationPicture;
pub(crate) use annotation_point::AnnotationPoint;
pub(crate) use annotation_volume::AnnotationVolume;
pub use level_annotations::LevelAnnotations;
