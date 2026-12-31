#![doc = include_str!("../README.md")]

pub(crate) mod clip_set;
pub(crate) mod model;
pub(crate) mod rig;
pub(crate) mod schema;
pub(crate) mod write;

#[cfg(test)]
mod tests;

pub use crate::clip_set::{ClipDefinition, ClipLayer, ClipMark, ClipSetDefinition, ClipSetSource};
pub use crate::model::{MaterialRemap, ModelDefinition, ModelDefinitions, ModelName, ModelProvenance, ModelSource};
pub use crate::rig::{HitShapeKind, JointLimit, RigBone, RigDefinition, RigJoint, RigJointKind, RigMask};
pub use crate::schema::ModelSchemas;
pub use crate::write::DefinitionText;
