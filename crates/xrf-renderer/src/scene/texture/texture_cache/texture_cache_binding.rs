use xrf_renderer_contract::RenderTextureFiltering;

use crate::pass::build::texel::create_texel;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_cache::texture_binding::TextureBinding;

/// Texels a side of the checker standing in for a base texture that cannot be had, and of each of its squares.
const CHECKER_SIZE: u32 = 16;
const CHECKER_SQUARE: u32 = 2;

impl TextureCache {
  /// Magenta and near black squares, as the WebGPU viewers stand in for a texture they cannot have.
  pub(super) fn create_checker(device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::TextureView {
    use wgpu::util::DeviceExt;

    let texels: Vec<u8> = (0..CHECKER_SIZE * CHECKER_SIZE)
      .flat_map(|index| {
        let (x, y): (u32, u32) = (
          index % CHECKER_SIZE / CHECKER_SQUARE,
          index / CHECKER_SIZE / CHECKER_SQUARE,
        );

        if (x + y) % 2 == 0 {
          [255, 0, 255, 255]
        } else {
          [16, 16, 16, 255]
        }
      })
      .collect();

    device
      .create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
          label: Some("checker"),
          size: wgpu::Extent3d {
            width: CHECKER_SIZE,
            height: CHECKER_SIZE,
            depth_or_array_layers: 1,
          },
          mip_level_count: 1,
          sample_count: 1,
          dimension: wgpu::TextureDimension::D2,
          format: wgpu::TextureFormat::Rgba8Unorm,
          usage: wgpu::TextureUsages::TEXTURE_BINDING,
          view_formats: &[],
          texture_binding_view_dimension: None,
        },
        Default::default(),
        &texels,
      )
      .create_view(&Default::default())
  }

  pub(super) fn create_solid(device: &wgpu::Device, queue: &wgpu::Queue, color: [u8; 4]) -> wgpu::TextureView {
    create_texel(device, queue, "solid", wgpu::TextureFormat::Rgba8Unorm, &color)
  }

  /// Samples the textures by the renderer's `filtering`, and has the array bound with each of `asked` beside it for the
  /// views that sample by another. One bound already is kept, so a picture starting or ending binds nothing else again.
  pub(crate) fn set_filterings(
    &mut self,
    device: &wgpu::Device,
    filtering: RenderTextureFiltering,
    asked: impl IntoIterator<Item = RenderTextureFiltering>,
  ) {
    let mut filterings: Vec<RenderTextureFiltering> = vec![filtering];

    for other in asked {
      if !filterings.contains(&other) {
        filterings.push(other);
      }
    }

    if self
      .bindings
      .iter()
      .map(TextureBinding::get_filtering)
      .eq(filterings.iter().copied())
    {
      return;
    }

    let mut held: Vec<TextureBinding> = std::mem::take(&mut self.bindings);

    self.bindings = filterings
      .into_iter()
      .map(
        |filtering| match held.iter().position(|binding| binding.get_filtering() == filtering) {
          Some(index) => held.swap_remove(index),
          None => TextureBinding::new(device, &self.layout, &self.slots, filtering),
        },
      )
      .collect();
  }

  /// The bindless group sampled by `filtering`, the renderer's for none or for one `set_filterings` was not asked for.
  /// Bound at group 1, below the per-batch groups, so switching batches never re-walks its views.
  pub(crate) fn get_bind_group(&self, filtering: Option<RenderTextureFiltering>) -> &wgpu::BindGroup {
    let binding: &TextureBinding = self
      .bindings
      .iter()
      .find(|binding| Some(binding.get_filtering()) == filtering)
      .unwrap_or(&self.bindings[0]);

    binding.get_bind_group()
  }
}
