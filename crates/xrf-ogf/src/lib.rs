#![doc = include_str!("../README.md")]

pub(crate) mod chunks;
pub(crate) mod data;
#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;
pub(crate) mod ogf_file;
pub(crate) mod ogf_skeleton;
pub(crate) mod patch;
pub(crate) mod residue;
pub(crate) mod survey;

#[cfg(test)]
mod tests;

pub use crate::chunks::level::{
  OgfChildrenLinkChunk, OgfFastpathChunk, OgfGeometryContainerChunk, OgfLodDefinitionChunk, OgfSwiContainerChunk,
  OgfTreeColor, OgfTreeDefinitionChunk,
};
pub use crate::chunks::mesh::{OgfChildrenChunk, OgfCollisionIndicesChunk, OgfCollisionVerticesChunk, OgfSwiDataChunk};
pub use crate::chunks::skeleton::{OgfBonesChunk, OgfIkDataChunk, OgfKinematicsChunk, OgfLodsChunk, OgfUserDataChunk};
pub use crate::chunks::visual::{OgfDescriptionChunk, OgfDescriptionTimeWidth, OgfHeaderChunk, OgfTextureChunk};
pub use crate::data::geometry::{
  OgfFvf, OgfGeometry, OgfStaticVertex, OgfTextureCoordinates, OgfVertex, OgfVertexData, OgfVertexLink, OgfVertexLinks,
};
pub use crate::data::lod::{OgfLodFacet, OgfLodVertex};
pub use crate::data::skeleton::{OgfBone, OgfBoneIkData, OgfJointIkData};
pub use crate::data::{OgfCollisionFace, OgfModelType, OgfSlideWindow};
pub use crate::ogf_file::OgfFile;
pub use crate::ogf_skeleton::OgfSkeleton;
pub use crate::patch::{OgfMotionRefsProcessor, OgfRefsPatchReport, OgfTextureRefsProcessor};
pub use crate::residue::{OgfChunkAccess, OgfNormalization, OgfResidue, OgfResidueCause};
pub use crate::survey::{OgfChunkEntry, OgfChunkSurvey, OgfChunksProcessor};
