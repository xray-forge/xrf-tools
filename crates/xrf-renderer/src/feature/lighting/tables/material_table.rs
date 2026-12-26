use wgpu::util::DeviceExt;
use xrf_math::EPS_S;

/// The engine's material table (`r2_material`), uploaded once and sampled by every pass that lights a surface.
pub(crate) struct MaterialTable {
  pub view: wgpu::TextureView,
  pub sampler: wgpu::Sampler,
}

impl MaterialTable {
  /// Columns, over `dot(L, N)`; few, since the response is nearly linear.
  pub(crate) const LUT_WIDTH: u32 = 128;

  /// Rows, over `dot(H, N)`; many, to resolve the specular lobe.
  pub(crate) const LUT_HEIGHT: u32 = 256;

  /// Slices, one for each lighting model a texture descriptor can choose.
  pub(crate) const LUT_DEPTH: u32 = 4;

  pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
    let view: wgpu::TextureView = device
      .create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
          label: Some("material table"),
          size: wgpu::Extent3d {
            width: Self::LUT_WIDTH,
            height: Self::LUT_HEIGHT,
            depth_or_array_layers: Self::LUT_DEPTH,
          },
          mip_level_count: 1,
          sample_count: 1,
          dimension: wgpu::TextureDimension::D3,
          format: wgpu::TextureFormat::Rg8Unorm,
          usage: wgpu::TextureUsages::TEXTURE_BINDING,
          view_formats: &[],
          texture_binding_view_dimension: None,
        },
        Default::default(),
        &Self::create_lut(),
      )
      .create_view(&Default::default());
    let sampler: wgpu::Sampler = device.create_sampler(&wgpu::SamplerDescriptor {
      label: Some("material table"),
      // As `smp_material` does: a texture's material can pass the last slice, which wraps to the first.
      address_mode_w: wgpu::AddressMode::Repeat,
      mag_filter: wgpu::FilterMode::Linear,
      min_filter: wgpu::FilterMode::Linear,
      ..Default::default()
    });

    Self { view, sampler }
  }

  /// Creates the engine's `$user$material` lookup as `r4_rendertarget_build_textures.cpp` builds it.
  ///
  /// Its texels are `Rg8Unorm`, slice by slice and row by row, diffuse in red and specular in green.
  pub(crate) fn create_lut() -> Vec<u8> {
    let mut data: Vec<u8> = Vec::with_capacity((Self::LUT_WIDTH * Self::LUT_HEIGHT * Self::LUT_DEPTH * 2) as usize);

    for slice in 0..Self::LUT_DEPTH {
      for y in 0..Self::LUT_HEIGHT {
        for x in 0..Self::LUT_WIDTH {
          let is_corner: bool = y == Self::LUT_HEIGHT - 1 && x == Self::LUT_WIDTH - 1;
          let texel: [u8; 2] = if is_corner {
            [255, 255]
          } else {
            Self::sample_material(slice, x, y)
          };

          data.extend_from_slice(&texel);
        }
      }
    }

    data
  }

  /// Returns one texel of a lighting model, quantised as the engine's `r4_rendertarget_build_textures.cpp` does.
  fn sample_material(slice: u32, x: u32, y: u32) -> [u8; 2] {
    let ld: f64 = f64::from(x) / f64::from(Self::LUT_WIDTH - 1);
    let ls: f64 = (f64::from(y) / f64::from(Self::LUT_HEIGHT - 1) + f64::from(EPS_S)) * ld.powf(1.0 / 32.0);

    let (diffuse, specular): (f64, f64) = match slice {
      // Looks like Oren-Nayar.
      0 => (ld.powf(0.75), ls.powf(16.0) * 0.5),
      // Looks like Blinn.
      1 => (ld.powf(0.9), ls.powf(24.0)),
      // Looks like Phong.
      2 => (ld, (ls * 1.01).powf(128.0)),
      // Looks like metal.
      _ => {
        let s0: f64 = (1.0 - (0.05 * (33.0 * ld).sin() + ld - ls).abs()).abs();
        let s1: f64 = (1.0 - (0.05 * (33.0 * ld * ls).cos() + ld - ls).abs()).abs();
        let s2: f64 = (1.0 - (ld - ls).abs()).abs();

        (ld, s0.max(s1).max(s2).powf(24.0) * ld.powf(1.0 / 7.0))
      }
    };

    [Self::quantise(diffuse), Self::quantise(specular)]
  }

  /// Quantises as `clampr(iFloor(value * 255.5f), 0, 255)`.
  fn quantise(value: f64) -> u8 {
    (value * 255.5).floor().clamp(0.0, 255.0) as u8
  }
}
