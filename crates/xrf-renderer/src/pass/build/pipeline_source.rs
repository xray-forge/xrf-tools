use xrf_error::XrfResult;
use xrf_renderer_core::{ComputePipelineDescription, PipelineCache, RenderPipelineDescription, ShaderSource};

use crate::shader::shader_library::ShaderLibrary;

/// Source of pipelines for a feature unit: the renderer's cache, which creates a missing pipeline from the shader
/// library with modules composed for the device's features.
#[derive(Clone, Copy)]
pub(crate) struct PipelineSource<'a> {
  pub cache: &'a PipelineCache,
  pub device: &'a wgpu::Device,
  pub shaders: &'a ShaderLibrary,
}

impl<'a> PipelineSource<'a> {
  /// Returns the render pipeline for `description`, creating it on first use.
  ///
  /// # Errors
  ///
  /// Returns an error when the module cannot be composed or wgpu refuses the module or the pipeline.
  pub(crate) fn get_render_pipeline(&self, description: &RenderPipelineDescription) -> XrfResult<wgpu::RenderPipeline> {
    self.cache.get_render_pipeline(self.device, self, description)
  }

  /// Returns the compute pipeline for `description`, creating it on first use.
  ///
  /// # Errors
  ///
  /// Returns an error when the module cannot be composed or wgpu refuses the module or the pipeline.
  pub(crate) fn get_compute_pipeline(
    &self,
    description: &ComputePipelineDescription,
  ) -> XrfResult<wgpu::ComputePipeline> {
    self.cache.get_compute_pipeline(self.device, self, description)
  }

  /// Creates the described render pipelines ahead of the frames that draw with them.
  ///
  /// # Errors
  ///
  /// Returns the first pipeline's error.
  pub(crate) fn warm(&self, render: &[RenderPipelineDescription]) -> XrfResult {
    self.cache.warm(self.device, self, render, &[])
  }
}

impl ShaderSource for PipelineSource<'_> {
  fn compose(&self, module: &str) -> XrfResult<String> {
    self.shaders.compose_for(module, self.device.features())
  }

  fn list_overrides(&self, module: &str) -> Vec<String> {
    self.shaders.list_overrides_for(module, self.device.features())
  }

  fn compose_shipped(&self, module: &str) -> XrfResult<String> {
    self.shaders.compose_shipped_for(module, self.device.features())
  }
}
