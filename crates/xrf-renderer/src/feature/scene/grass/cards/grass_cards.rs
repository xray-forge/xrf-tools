use xrf_renderer_contract::RenderGrassSettings;

use crate::context::gpu_requirements::can_trace;
use crate::feature::scene::grass::build::grass_ring::GrassRing;

/// The grass that casts a view's shadows (`shaders/grass/cards.wgsl`): the tufts near its eye stood and swayed as the
/// frame draws them each frame, their triangles' corners and records and how many stand; the structure built over them,
/// which the view's own top level holds beside the scene's where it traces its light, and the draw of them into the
/// near sun cascades where those shadow the frame (`shaders/grass/card_shadow.wgsl`).
pub(crate) struct GrassCards {
  pub vertices: wgpu::Buffer,
  pub triangles: wgpu::Buffer,
  /// Each window cell's triangles and then the first of them, and each of its tufts' first within it, which lay the
  /// triangles out in the window's order (`fit_window`).
  pub cells: wgpu::Buffer,
  pub firsts: wgpu::Buffer,
  /// The window's tuft each triangle laid out stands for.
  pub tufts: wgpu::Buffer,
  /// The triangles the last layout asked for, past the room too.
  pub count: wgpu::Buffer,
  /// The cascades' indirect draw of the corners that stand.
  pub draw: wgpu::Buffer,
  /// Triangles they hold at most (`get_capacity`).
  pub capacity: u32,
  /// The structure over them, on a device that traces rays alone: one that cannot holds no structure's input.
  pub blas: Option<wgpu::Blas>,
}

impl GrassCards {
  /// The least and the most triangles the cards hold, and how much more room than their tufts asked they are given
  /// (`get_capacity`).
  const ASKED_MARGIN: f32 = 1.25;
  const LEAST_CAPACITY: u32 = 1 << 14;
  const MOST_CAPACITY: u32 = 1 << 21;
  /// Metres the cards reach at most.
  const MOST_REACH: f32 = 150.0;
  /// Bytes a triangle's corners and its record take.
  const VERTEX_BYTES: u64 = 36;
  const TRIANGLE_BYTES: u64 = 16;
  /// Bytes naming a triangle's tuft take.
  const TUFT_BYTES: u64 = 4;
  /// The top-level instance's custom index (`SCENE_GRASS_CARDS`), past any of the scene's.
  pub(crate) const INSTANCE: u32 = 0x00ff_ffff;
  /// The instance mask's bit for shadow rays (`SCENE_MASK_CARD_SHADOWS`), set while the grass casts its shadows.
  /// A surfaces' ray leaves this and `REFLECTION_MASK` out (`SCENE_MASK_SCENE`).
  pub(crate) const SHADOW_MASK: u8 = 0x02;
  /// The instance mask's bit for the water's reflected rays (`SCENE_MASK_CARD_REFLECTIONS`), set whenever the cards
  /// are traced.
  pub(crate) const REFLECTION_MASK: u8 = 0x04;
  /// The share of their reach over which the cards fade out.
  const FADE_SHARE: f32 = 0.2;
  /// Metres from the eye past which only a share of the tufts stand as cards while they only cast the cascades'
  /// shadows (`card_kept` in `shaders/grass/card_thinning.wgsl`); every far tuft cost three milliseconds over 150 m.
  pub(crate) const THIN_FROM: f32 = 40.0;
  /// A thinning distance past any tuft, for traced cards: finite, as the GPU flushes the largest float's reciprocal to
  /// nought.
  const NEVER_THINNED: f32 = 1.0e6;

  /// Cards holding `capacity` triangles at most, and the structure over them where the device traces rays, refit in
  /// place while their tufts stand as at its last build (`GrassCardBuild`).
  pub(crate) fn new(device: &wgpu::Device, capacity: u32) -> Self {
    let is_traceable: bool = can_trace(device);
    let triangles_most: u64 = u64::from(capacity);
    let buffer = |label: &str, size: u64, usage: wgpu::BufferUsages| Self::create_buffer(device, label, size, usage);
    let mut vertices_usage: wgpu::BufferUsages = wgpu::BufferUsages::empty();

    vertices_usage.set(wgpu::BufferUsages::BLAS_INPUT, is_traceable);
    // The tests alone read the corners back.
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
    // Four words, as a stats readback copies them.
    let count: wgpu::Buffer = buffer("grass card count", 16, wgpu::BufferUsages::COPY_SRC);
    let draw: wgpu::Buffer = buffer("grass card draw", 16, wgpu::BufferUsages::INDIRECT);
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
      count,
      draw,
      capacity,
      blas,
    }
  }

  /// Sizes the window's counts to `cells` cells of the ring about the eye's and `tufts` tufts in them, made again
  /// where they hold another number.
  pub(crate) fn fit_window(&mut self, device: &wgpu::Device, cells: u32, tufts: u32) {
    if Self::get_words(&self.cells) != cells {
      self.cells = Self::create_window_buffer(device, "grass card cells", cells);
    }

    if Self::get_words(&self.firsts) != tufts {
      self.firsts = Self::create_window_buffer(device, "grass card firsts", tufts);
    }
  }

  /// Triangles the cards hold, `current` held now and their tufts having last asked for `asked`: `ASKED_MARGIN` more
  /// than asked, as a power of two; grown at once and shrunk only once that falls to half the room.
  pub(crate) fn get_capacity(current: u32, asked: u32) -> u32 {
    let wanted: u32 = ((asked as f32 * Self::ASKED_MARGIN) as u32)
      .next_power_of_two()
      .clamp(Self::LEAST_CAPACITY, Self::MOST_CAPACITY);

    if wanted > current || wanted.saturating_mul(2) <= current {
      wanted
    } else {
      current
    }
  }

  /// Metres from the eye within which the cards stand a tuft for `settings`, no further than `most` where it is given,
  /// and the last of them over which they fade.
  pub(crate) fn get_reach(settings: &RenderGrassSettings, most: Option<f32>) -> (f32, f32) {
    let reach: f32 = most
      .map_or(settings.shadow_radius, |most| settings.shadow_radius.min(most))
      .clamp(1.0, Self::MOST_REACH);

    (reach, reach * Self::FADE_SHARE)
  }

  /// Metres from the eye within which the traced cards stand every tuft whole, short of their fade: a water's ray
  /// meets the grass as cards within it and walks the grass's layers past it.
  pub(crate) fn get_whole_reach(settings: &RenderGrassSettings) -> f32 {
    let (reach, fade): (f32, f32) = Self::get_reach(settings, None);

    reach - fade
  }

  /// Metres from the eye past which only a share of the tufts stand as cards: `THIN_FROM` for the cascades alone, and
  /// never while `is_traced`, so a reflection does not change its look as the eye comes nearer.
  pub(crate) fn get_thin_from(is_traced: bool) -> f32 {
    if is_traced {
      Self::NEVER_THINNED
    } else {
      Self::THIN_FROM
    }
  }

  /// Slots each way from the eye's that `reach` spans: the eye stands up to half a slot off its slot's middle.
  pub(crate) fn get_slots(reach: f32) -> u32 {
    (reach / GrassRing::SLOT_METERS) as u32 + 2
  }

  /// Ring cells about the eye's whose tufts may stand within `slots` of it.
  pub(crate) fn get_window_cells(slots: u32) -> u32 {
    (slots * 2 + 1) * (slots * 2 + 1)
  }

  /// A word for each of `words`, one at least, as a binding holds.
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

  /// The first `triangles` of the cards, those not laid out marked as none by their corners.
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
