use xrf_renderer_contract::RenderTextureFiltering;

use crate::scene::texture::texel::create_texel;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_cache::texture_binding::TextureBinding;
use crate::scene::texture::texture_cache::texture_binding_source::TextureBindingSource;

/// Side of the placeholder checker for a missing base texture, and of each square, in texels.
const CHECKER_SIZE: u32 = 16;
const CHECKER_SQUARE: u32 = 2;

impl TextureCache {
  /// Creates a checker of magenta and near black squares.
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

  /// Sets the renderer's `filtering` and binds the array with each of `asked` too. Existing bindings are kept.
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
    let source: TextureBindingSource<'_> = TextureBindingSource {
      slots: &self.slots,
      sizes: &self.sizes,
    };

    self.bindings = filterings
      .into_iter()
      .map(
        |filtering| match held.iter().position(|binding| binding.get_filtering() == filtering) {
          Some(index) => held.swap_remove(index),
          None => TextureBinding::new(device, &self.layout, &source, filtering),
        },
      )
      .collect();
  }

  /// Returns the bindless group for `filtering`, or the renderer's for `None` or a filtering not passed to
  /// `set_filterings`.
  ///
  /// It is bound at group 1, below the per-batch groups, so switching batches does not rebind its views.
  pub(crate) fn get_bind_group(&self, filtering: Option<RenderTextureFiltering>) -> &wgpu::BindGroup {
    let binding: &TextureBinding = self
      .bindings
      .iter()
      .find(|binding| Some(binding.get_filtering()) == filtering)
      .unwrap_or(&self.bindings[0]);

    binding.get_bind_group()
  }
}
