//! Arguments of the level map commands: the levels, what a map covers and its quality, what it shows under which
//! weather, its annotations and its file.

mod level_map_annotation_arguments;
mod level_map_look_arguments;
mod level_map_output_arguments;
mod level_map_request_arguments;
mod level_selection_arguments;

pub(crate) use level_map_annotation_arguments::LevelMapAnnotationArguments;
pub(crate) use level_map_look_arguments::LevelMapLookArguments;
pub(crate) use level_map_output_arguments::LevelMapOutputArguments;
pub(crate) use level_map_request_arguments::LevelMapRequestArguments;
pub(crate) use level_selection_arguments::LevelSelectionArguments;
