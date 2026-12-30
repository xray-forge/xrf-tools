//! Texture builds from `.thm` descriptors, and the descriptors of encoded textures.

mod build_thm_texture_normal_map;
mod build_thm_texture_omission;
mod build_thm_texture_options;
mod build_thm_texture_processor;
mod build_thm_texture_recipe;
mod build_thm_texture_result;
mod texture_encoded_descriptor;

#[cfg(test)]
mod tests;

pub use build_thm_texture_normal_map::BuildThmTextureNormalMap;
pub use build_thm_texture_omission::BuildThmTextureOmission;
pub use build_thm_texture_options::BuildThmTextureOptions;
pub use build_thm_texture_processor::BuildThmTextureProcessor;
pub use build_thm_texture_recipe::BuildThmTextureRecipe;
pub use build_thm_texture_result::BuildThmTextureResult;
pub use texture_encoded_descriptor::TextureEncodedDescriptor;
