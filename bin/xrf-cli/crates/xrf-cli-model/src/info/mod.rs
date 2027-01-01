//! Text of what is in a glTF model, which version control compares.

pub(crate) mod bone_order;
pub(crate) mod command;
pub(crate) mod model_clip_report;
pub(crate) mod model_material_report;
pub(crate) mod model_node_report;
pub(crate) mod model_nodes;
pub(crate) mod model_part_report;
pub(crate) mod number_text;
pub(crate) mod report;

#[cfg(test)]
mod tests;

pub(crate) use command::InfoCommand;
