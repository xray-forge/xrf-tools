use xrf_error::XrfResult;
use xrf_renderer_core::{ComputePipelineDescription, PipelineCache, RenderPipelineDescription, ShaderSource};

use crate::shader::shader_library::ShaderLibrary;

/// Where a feature unit asks for its pipelines: the renderer's cache, making what it lacks on the device from the
/// shader library, each module composed for the device's features.
#[derive(Clone, Copy)]
pub(crate) struct PipelineSource<'a> {
  pub cache: &'a PipelineCache,
  pub device: &'a wgpu::Device,
  pub shaders: &'a ShaderLibrary,
}

impl<'a> PipelineSource<'a> {
  /// The render pipeline `description` describes, made once.
  ///
  /// # Errors
  ///
  /// Returns an error when the module cannot be composed or wgpu refuses the module or the pipeline.
  pub(crate) fn get_render_pipeline(&self, description: &RenderPipelineDescription) -> XrfResult<wgpu::RenderPipeline> {
    self.cache.get_render_pipeline(self.device, self, description)
  }

  /// The compute pipeline `description` describes, made once.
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

  /// Makes the render pipelines described ahead of the frames that draw with them.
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
