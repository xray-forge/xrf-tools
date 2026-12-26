use xrf_renderer_contract::RenderGrassSettings;

use crate::context::gpu_requirements::can_trace;
use crate::feature::scene::grass::build::grass_ring::GrassRing;
use crate::feature::scene::grass::cards::grass_card_draw::GrassCardDraw;

/// Triangles of the tufts near the eye, rebuilt each frame as they sway, that cast the grass's shadows
/// (`shaders/grass/cards.wgsl`).
///
/// Where the view traces its light, their structure joins its top level. Where the sun's cascades shadow the frame, the
/// near ones draw them (`shaders/grass/card_shadow.wgsl`).
pub(crate) struct GrassCards {
  pub vertices: wgpu::Buffer,
  pub triangles: wgpu::Buffer,
  /// First triangle of each window cell, and of each tuft within its cell, in the window's order (`fit_window`).
  pub cells: wgpu::Buffer,
  pub firsts: wgpu::Buffer,
  /// Window tuft of each triangle laid out.
  pub tufts: wgpu::Buffer,
  /// Cascades' indirect draw, and the triangles the last layout asked for (`GrassCardDraw`).
  pub draw: wgpu::Buffer,
  /// Most triangles the cards hold (`GrassCardCapacity`).
  pub capacity: u32,
  /// Acceleration structure over the cards, `None` on a device that cannot trace rays.
  pub blas: Option<wgpu::Blas>,
}

impl GrassCards {
  /// Farthest reach of the cards, in metres.
  const MOST_REACH: f32 = 150.0;
  /// Bytes of a triangle's corners and of its record.
  const VERTEX_BYTES: u64 = 36;
  const TRIANGLE_BYTES: u64 = 16;
  /// Bytes of a triangle's tuft index.
  const TUFT_BYTES: u64 = 4;
  /// Custom index of the top-level instance (`SCENE_GRASS_CARDS`), past any of the scene's.
  pub(crate) const INSTANCE: u32 = 0x00ff_ffff;
  /// Instance mask bit for shadow rays (`SCENE_MASK_CARD_SHADOWS`), set while the grass casts shadows. A surface's ray
  /// excludes it and `REFLECTION_MASK` (`SCENE_MASK_SCENE`).
  pub(crate) const SHADOW_MASK: u8 = 0x02;
  /// Instance mask bit for the water's reflected rays (`SCENE_MASK_CARD_REFLECTIONS`), set whenever the cards are
  /// traced.
  pub(crate) const REFLECTION_MASK: u8 = 0x04;
  /// Share of the reach over which the cards fade out.
  const FADE_SHARE: f32 = 0.2;
  /// Distance from the eye in metres past which untraced cards thin out (`card_kept` in
  /// `shaders/grass/card_thinning.wgsl`), since drawing every far tuft into the cascades is slow.
  pub(crate) const THIN_FROM: f32 = 40.0;
  /// Thinning distance past any tuft, for traced cards. It is finite, since the GPU flushes the reciprocal of the
  /// largest float to 0.
  const NEVER_THINNED: f32 = 1.0e6;

  /// Creates cards of at most `capacity` triangles, with an updatable structure over them where the device traces rays.
  pub(crate) fn new(device: &wgpu::Device, capacity: u32) -> Self {
    let is_traceable: bool = can_trace(device);
    let triangles_most: u64 = u64::from(capacity);
    let buffer = |label: &str, size: u64, usage: wgpu::BufferUsages| Self::create_buffer(device, label, size, usage);
    let mut vertices_usage: wgpu::BufferUsages = wgpu::BufferUsages::empty();

    vertices_usage.set(wgpu::BufferUsages::BLAS_INPUT, is_traceable);
    // Only the tests read the corners back.
    vertices_usage.set(wgpu::BufferUsages::COPY_SRC, cfg!(test));

    let vertices: wgpu::Buffer = buffer(
      "grass card vertices",
      triangles_most * Self::VERTEX_BYTES,
      vertices_usage,
    );
    let triangles: wgpu::Buffer = buffer(
      "grass card triangles",
      triangles_most * Self::TRIANGLE_BYTES,
      wgpu::BufferUsages::empty(),
    );
    let tufts: wgpu::Buffer = buffer(
      "grass card tufts",
      triangles_most * Self::TUFT_BYTES,
      wgpu::BufferUsages::empty(),
    );
    let draw: wgpu::Buffer = buffer(
      "grass card draw",
      GrassCardDraw::BUFFER_BYTES,
      wgpu::BufferUsages::INDIRECT | wgpu::BufferUsages::COPY_SRC,
    );
    let blas: Option<wgpu::Blas> = is_traceable.then(|| {
      device.create_blas(
        &wgpu::CreateBlasDescriptor {
          label: Some("grass cards"),
          flags: wgpu::AccelerationStructureFlags::PREFER_FAST_BUILD | wgpu::AccelerationStructureFlags::ALLOW_UPDATE,
          update_mode: wgpu::AccelerationStructureUpdateMode::PreferUpdate,
        },
        wgpu::BlasGeometrySizeDescriptors::Triangles {
          descriptors: vec![Self::get_size(capacity)],
        },
      )
    });

    Self {
      vertices,
      triangles,
      cells: Self::create_window_buffer(device, "grass card cells", 1),
      firsts: Self::create_window_buffer(device, "grass card firsts", 1),
      tufts,
      draw,
      capacity,
      blas,
    }
  }

  /// Sizes the window's buffers to `cells` ring cells around the eye and their `tufts`, remaking them when a size
  /// changes.
  pub(crate) fn fit_window(&mut self, device: &wgpu::Device, cells: u32, tufts: u32) {
    if Self::get_words(&self.cells) != cells {
      self.cells = Self::create_window_buffer(device, "grass card cells", cells);
    }

    if Self::get_words(&self.firsts) != tufts {
      self.firsts = Self::create_window_buffer(device, "grass card firsts", tufts);
    }
  }

  /// Returns the cards' reach for `settings`, at most `most`, and the length of the fade at its end, both in metres.
  pub(crate) fn get_reach(settings: &RenderGrassSettings, most: Option<f32>) -> (f32, f32) {
    let reach: f32 = most
      .map_or(settings.shadow_radius, |most| settings.shadow_radius.min(most))
      .clamp(1.0, Self::MOST_REACH);

    (reach, reach * Self::FADE_SHARE)
  }

  /// Returns the distance in metres within which traced cards do not fade. A water ray meets the grass as cards inside
  /// it and walks the grass's layers past it.
  pub(crate) fn get_whole_reach(settings: &RenderGrassSettings) -> f32 {
    let (reach, fade): (f32, f32) = Self::get_reach(settings, None);

    reach - fade
  }

  /// Returns the distance in metres past which cards thin out: `THIN_FROM` for the cascades alone, and none while
  /// `is_traced`, so a reflection keeps its look as the eye approaches.
  pub(crate) fn get_thin_from(is_traced: bool) -> f32 {
    if is_traced {
      Self::NEVER_THINNED
    } else {
      Self::THIN_FROM
    }
  }

  /// Returns the slots `reach` spans each way from the eye's, which may stand half a slot off its slot's middle.
  pub(crate) fn get_slots(reach: f32) -> u32 {
    (reach / GrassRing::SLOT_METERS) as u32 + 2
  }

  /// Returns the number of ring cells within `slots` of the eye's.
  pub(crate) fn get_window_cells(slots: u32) -> u32 {
    (slots * 2 + 1) * (slots * 2 + 1)
  }

  /// Creates a buffer of `words` words, at least one, since a binding cannot be empty.
  fn create_window_buffer(device: &wgpu::Device, label: &str, words: u32) -> wgpu::Buffer {
    Self::create_buffer(device, label, u64::from(words.max(1)) * 4, wgpu::BufferUsages::empty())
  }

  fn create_buffer(device: &wgpu::Device, label: &str, size: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
      label: Some(label),
      size,
      usage: wgpu::BufferUsages::STORAGE | usage,
      mapped_at_creation: false,
    })
  }

  fn get_words(buffer: &wgpu::Buffer) -> u32 {
    (buffer.size() / 4) as u32
  }

  /// Returns the geometry size of the first `triangles` cards; the ones not laid out have NaN corners.
  pub(crate) fn get_size(triangles: u32) -> wgpu::BlasTriangleGeometrySizeDescriptor {
    wgpu::BlasTriangleGeometrySizeDescriptor {
      vertex_format: wgpu::VertexFormat::Float32x3,
      vertex_count: triangles * 3,
      index_format: None,
      index_count: None,
      flags: wgpu::AccelerationStructureGeometryFlags::empty(),
    }
  }
}
