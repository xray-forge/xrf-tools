use xrf_streaming::LoadWorkers;

use crate::scene::level::load::level_part_staging::LevelPartStaging;

/// One depth atlas of the local lights' faces, made ahead on a loader thread or in the frame that first needs it.
///
/// The driver takes about a millisecond to make one, which a frame that draws a level for the first time cannot spare.
pub(crate) struct LightShadowMap {
  label: &'static str,
  view: Option<wgpu::TextureView>,
  staging: LevelPartStaging<wgpu::TextureView>,
}

impl LightShadowMap {
  /// Returns the atlas named `label`, not made yet.
  pub(crate) fn new(label: &'static str) -> Self {
    Self {
      label,
      view: None,
      staging: LevelPartStaging::default(),
    }
  }

  /// Returns the atlas while it is held.
  pub(crate) fn get(&self) -> Option<&wgpu::TextureView> {
    self.view.as_ref()
  }

  /// Returns whether it is held, or made ahead and not held yet.
  pub(crate) fn is_made(&self) -> bool {
    self.view.is_some() || self.staging.is_staged()
  }

  /// Makes the atlas ahead on `workers`, `size` texels a side, unless it is made already.
  pub(crate) fn stage(&mut self, device: &wgpu::Device, workers: &LoadWorkers, size: u32) {
    if self.is_made() {
      return;
    }

    let (device, label): (wgpu::Device, &'static str) = (device.clone(), self.label);

    self
      .staging
      .stage(workers, label, move || Self::create(&device, label, size));
  }

  /// Holds the atlas from now on: the one made ahead, or one made here when none is ready.
  pub(crate) fn hold(&mut self, device: &wgpu::Device, size: u32) {
    if self.view.is_some() {
      return;
    }

    let view: wgpu::TextureView = self
      .staging
      .take()
      .unwrap_or_else(|| Self::create(device, self.label, size));

    // One still being made comes too late.
    self.staging.cancel();
    self.view = Some(view);
  }

  /// Drops an atlas made ahead that nothing needed.
  pub(crate) fn unstage(&mut self) {
    self.staging.cancel();
  }

  /// Creates an atlas `size` texels a side.
  pub(crate) fn create(device: &wgpu::Device, label: &'static str, size: u32) -> wgpu::TextureView {
    device
      .create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
          width: size,
          height: size,
          depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
      })
      .create_view(&Default::default())
  }
}
