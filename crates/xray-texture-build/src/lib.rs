#![doc = include_str!("../README.md")]

mod build;
mod texture_encoded_descriptor;

pub use crate::build::{
  BuildThmTextureNormalMap, BuildThmTextureOmission, BuildThmTextureOptions, BuildThmTextureProcessor,
  BuildThmTextureRecipe, BuildThmTextureResult,
};
pub use crate::texture_encoded_descriptor::TextureEncodedDescriptor;
