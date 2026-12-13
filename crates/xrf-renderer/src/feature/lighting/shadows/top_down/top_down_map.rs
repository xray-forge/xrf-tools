use xrf_math::glam;
use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::{CameraView, RenderRect, StaticLayout};
use xrf_renderer_core::{
  GraphBuffer, GraphBufferAccess, GraphDeclaration, GraphDepthAttachment, GraphTexture, GraphTextureDescriptor,
  UniformBinding,
};

use crate::feature::lighting::shadows::cascades::sun_shadow_maps::SunShadowMaps;
use crate::feature::lighting::shadows::shadow_casters::ShadowCasters;
use crate::feature::lighting::shadows::shadow_frame::ShadowFrame;
use crate::feature::lighting::shadows::static_shadow_pass::StaticShadowPass;
use crate::feature::lighting::shadows::top_down::top_down_shape::TopDownShape;
use crate::feature::scene::statics::cull::shadow_cull::ShadowCull;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::feature::scene::statics::draw::static_layout_bindings::StaticLayoutBindings;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::weather::water::draw::water_depth_parameters::WaterDepthParameters;
use crate::feature::weather::water::draw::water_groups::WaterGroups;
use crate::feature::weather::water::water_uniform::WaterUniform;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::static_scene_handles::StaticSceneHandles;
use crate::frame::targets::texture_copy::add_texture_copy;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;
use crate::pass::build::indirect_args::IndirectArgs;
use crate::pass::toroidal_scroll::toroidal_scroll_parameters::ToroidalScrollParameters;
use crate::pass::toroidal_scroll::toroidal_scroll_uniform::ToroidalScrollUniform;
use crate::pass::view::camera_uniform::CameraUniform;
use crate::pass::view::view_binding::ViewBinding;

/// A square of the level around the camera seen straight down, as its shape lays it out: a depth whose every texel says
/// how high the first thing over that column stands. It moves a whole step at a time. Moved at the same height with
/// nothing changed under it, it keeps what it holds, shifted, and draws only the strips it did not cover before;
/// otherwise it is drawn again whole, by the level's shadow casters.
pub(crate) struct TopDownMap {
  /// Reversed: one at the height it is seen from, nought where nothing stands.
  pub depth: wgpu::TextureView,
  /// The views of the regions it draws this frame, the whole map or its strips, and the slots of the view's shadow
  /// culls each is culled into, in the order `get_regions` lists them.
  views: [ViewBinding; 2],
  slots: [u32; 2],
  /// Where it was drawn, centred and seen from, and what the scene held then, or none before it was.
  drawn: Option<(Vec3, usize)>,
  /// Whether this frame draws it, as `commit` took it, and how.
  is_due: bool,
  draw: TopDownDraw,
  /// The draw offered this frame, where it wants one, and the turn it is offered on.
  offer: Option<TopDownOffer>,
  turn: TimeSliceTurn,
  /// Frames since it was last drawn, which a change of what the scene holds alone waits out.
  since: u32,
  shape: TopDownShape,
}

/// A region a map's pass draws as its passes take it: the view it is drawn by, the region, where its draw arguments
/// start and its draws.
type TopDownRegion<'a> = (
  &'a ViewBinding,
  [u32; 4],
  u64,
  [StaticDrawParameters; StaticLayout::COUNT],
);

/// A draw a map offers: where it is centred, what the scene holds for it, and how it is drawn.
#[derive(Clone, Copy, Debug)]
struct TopDownOffer {
  center: Vec3,
  contents: usize,
  draw: TopDownDraw,
}

/// How a map due this frame is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
enum TopDownDraw {
  Whole,
  /// Shifted by the texels across and down a texel reads its old self from, its uncovered strips drawn, each a region
  /// of texels across, down, wide and high.
  Shifted {
    offset: (i32, i32),
    strips: [Option<[u32; 4]>; 2],
  },
}

impl TopDownDraw {
  /// The regions of a map `resolution` texels across it culls and draws, each by a cut of its own: the whole map, or
  /// its strips.
  fn get_regions(self, resolution: u32) -> [Option<[u32; 4]>; 2] {
    match self {
      Self::Whole => [Some([0, 0, resolution, resolution]), None],
      Self::Shifted { strips, .. } => strips,
    }
  }
}

impl TopDownMap {
  /// Frames a map drawn before waits at most for a draw it wants.
  pub(crate) const WAIT_MOST: u32 = 8;
  /// What shifting the whole map costs, as texels of a draw.
  const SHIFT_SHARE: f32 = 1.0 / 8.0;

  pub(crate) fn new(device: &wgpu::Device, view_layout: &wgpu::BindGroupLayout, shape: TopDownShape) -> Self {
    let view = || ViewBinding::new(device, view_layout);

    Self {
      depth: device
        .create_texture(&wgpu::TextureDescriptor {
          label: Some(shape.label),
          size: wgpu::Extent3d {
            width: shape.resolution,
            height: shape.resolution,
            depth_or_array_layers: 1,
          },
          mip_level_count: 1,
          sample_count: 1,
          dimension: wgpu::TextureDimension::D2,
          format: SunShadowMaps::FORMAT,
          usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC,
          view_formats: &[],
          texture_binding_view_dimension: None,
        })
        .create_view(&Default::default()),
      views: [view(), view()],
      slots: [0; 2],
      drawn: None,
      is_due: false,
      draw: TopDownDraw::Whole,
      offer: None,
      turn: TimeSliceTurn::default(),
      since: 0,
      shape,
    }
  }

  /// How it is laid out.
  pub(crate) fn get_shape(&self) -> TopDownShape {
    self.shape
  }

  /// Makes it `width` metres across, its step a whole 64 texels of it, drawn again where that changes it.
  pub(crate) fn fit_width(&mut self, width: f32) {
    if width == self.shape.width {
      return;
    }

    self.shape.width = width;
    self.shape.step = width / self.shape.resolution as f32 * 64.0;
    self.drawn = None;
  }

  /// Whether this frame draws it, as `commit` took it.
  pub(crate) fn is_due(&self) -> bool {
    self.is_due
  }

  /// Its centre in `x` and `z`, its half width, and the height it is seen from; seen from under everything before it
  /// was drawn, so nothing is covered.
  pub(crate) fn get_window(&self) -> Vec4 {
    match self.drawn {
      Some((center, _)) => Vec4::new(center.x, center.z, self.shape.width / 2.0, center.y),
      None => Self::get_unmade_window(self.shape),
    }
  }

  /// The window of a map of `shape` not drawn yet: centred nowhere, seen from far below.
  pub(crate) fn get_unmade_window(shape: TopDownShape) -> Vec4 {
    Vec4::new(0.0, 0.0, shape.width / 2.0, -1e9)
  }

  /// The strips a map `resolution` texels across did not cover before it moved so a texel reads its old self
  /// `(across, down)` texels away: the columns it moved into, every row of them, and the rows it moved into, of the
  /// other columns. Each a region of texels across, down, wide and high.
  pub(crate) fn get_strips((across, down): (i32, i32), resolution: u32) -> [Option<[u32; 4]>; 2] {
    let size: i32 = resolution.cast_signed();
    let columns: Option<[u32; 4]> = match across {
      0 => None,
      across if across > 0 => Some([(size - across).cast_unsigned(), 0, across.cast_unsigned(), resolution]),
      across => Some([0, 0, across.unsigned_abs(), resolution]),
    };
    let (first, last): (i32, i32) = (across.min(0).abs(), size - across.max(0));
    let rows: Option<[u32; 4]> = match down {
      0 => None,
      down if down > 0 => Some([
        first.cast_unsigned(),
        (size - down).cast_unsigned(),
        (last - first).cast_unsigned(),
        down.cast_unsigned(),
      ]),
      down => Some([
        first.cast_unsigned(),
        0,
        (last - first).cast_unsigned(),
        down.unsigned_abs(),
      ]),
    };

    [columns, rows]
  }

  /// Centres it over the camera, a whole step at a time, and offers a draw to `scheduler` where it moved or the scene
  /// changed under it: at once where it was never drawn, else within `WAIT_MOST` frames, as it holds what it covers by
  /// a margin past a step. Moved alone, it is offered shifted, its uncovered strips drawn.
  pub(crate) fn offer(&mut self, frame: &ShadowFrame<'_>, scheduler: &mut TimeSliceScheduler) {
    let position: Vec3 = frame.camera.position;
    let step: f32 = self.shape.step;
    let center: Vec3 = Vec3::new(
      (position.x / step).round() * step,
      (position.y / self.shape.height_step).round() * self.shape.height_step + self.shape.height,
      (position.z / step).round() * step,
    );
    let scene = frame.scene;
    let half: f32 = self.shape.width / 2.0;

    self.is_due = false;
    self.offer = None;
    self.since = self.since.saturating_add(1);

    let is_moved: bool = self.drawn.is_none_or(|(drawn, _)| drawn != center);
    // Only an item coming or going over the square it covers changes it.
    let is_changed: bool = self.drawn.is_some_and(|(_, contents)| {
      scene.is_changed_since(contents, |sphere| {
        (sphere.x - center.x).abs() <= half + sphere.w && (sphere.z - center.z).abs() <= half + sphere.w
      })
    });

    if !is_moved && (!is_changed || self.since < self.shape.content_delay) {
      self.turn.rest();

      return;
    }

    let texels: f32 = (self.shape.resolution as f32).powi(2);
    let draw: TopDownDraw = match self.drawn.filter(|_| !is_changed) {
      Some((drawn, _)) => self
        .get_shift(drawn, center)
        .map_or(TopDownDraw::Whole, |offset| TopDownDraw::Shifted {
          offset,
          strips: Self::get_strips(offset, self.shape.resolution),
        }),
      None => TopDownDraw::Whole,
    };
    let (passes, units): (&'static [&'static str], f32) = match draw {
      TopDownDraw::Whole => (self.shape.passes, texels),
      TopDownDraw::Shifted { strips, .. } => (
        self.shape.shift_passes,
        strips
          .iter()
          .flatten()
          .map(|[.., width, height]| (*width * *height) as f32)
          .sum::<f32>()
          + texels * Self::SHIFT_SHARE,
      ),
    };
    let job: TimeSliceJob = if self.drawn.is_none() {
      TimeSliceJob::new_now(passes, self.shape.seed, units)
    } else {
      TimeSliceJob::new_waiting(passes, self.shape.seed, units, Self::WAIT_MOST)
    };

    self.turn.offer(scheduler, job);
    self.offer = Some(TopDownOffer {
      center,
      contents: scene.get_contents(),
      draw,
    });
  }

  /// Readies the draw `offer` offered, where `scheduler` granted it, each region it draws a view of `culls`; one not
  /// granted waits a frame more. `encoder` takes what readying it writes.
  pub(crate) fn commit(
    &mut self,
    encoder: &mut FrameEncoder,
    frame: &ShadowFrame<'_>,
    (scheduler, culls): (&TimeSliceScheduler, &mut ShadowCulls),
  ) {
    let Some(TopDownOffer { center, contents, draw }) = self.offer.take() else {
      return;
    };

    if self.turn.take(scheduler) == 0 {
      return;
    }

    let scene = frame.scene;
    let kind: ShadowCull = if self.shape.is_water {
      ShadowCull::Water
    } else {
      ShadowCull::Cascade
    };

    let regions: Vec<[u32; 4]> = draw.get_regions(self.shape.resolution).into_iter().flatten().collect();
    // Drawn whole or not at all: with too few of the frame's slots left, it is owed the next.
    let Some(slots) = culls.claim_slots(regions.len() as u32) else {
      self.turn.defer();

      return;
    };

    for ((index, region), slot) in regions.into_iter().enumerate().zip(slots) {
      let [x, y, width, height] = region;
      let camera: CameraUniform = CameraUniform::new(
        &Self::create_view(self.shape, center, region),
        RenderRect {
          x: x.cast_signed(),
          y: y.cast_signed(),
          width,
          height,
        },
        Vec4::ZERO,
      );
      culls.cull(encoder, &scene.cull, slot, &camera.planes, kind);
      self.slots[index] = slot;
      self.views[index].write(encoder, &camera);
    }

    self.is_due = true;
    self.draw = draw;
    self.drawn = Some((center, contents));
    self.since = 0;
  }

  /// Forgets what it holds, its camera having cut away: drawn again whole at once over where the camera stands, its
  /// window unmade until then, rather than shown about the old place for the frames its draw could wait.
  pub(crate) fn cut(&mut self) {
    self.drawn = None;
  }

  /// Forgets that this frame drew it, where its frame was not submitted: it draws again.
  pub(crate) fn abandon_frame(&mut self) {
    if self.is_due {
      self.is_due = false;
      self.drawn = None;
    }
  }

  /// Declares its draw into `depth`, where this frame's `commit` took it: whole; or shifted from a copy of itself, its
  /// strips drawn over; each region from its slot of the view's shadow culls. Drawn of the level's shadow casters, or
  /// of its water, its waves lifted by `water`, where it is a map of the water.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration { graph, runtime, .. }: GraphDeclaration<'_, 'a>,
    ViewRecord {
      passes,
      textures,
      statics,
      shadow_culls: culled,
      ..
    }: ViewRecord<'a>,
    depth: GraphTexture,
    water: Option<UniformBinding<WaterUniform>>,
  ) {
    if !self.is_due {
      return;
    }

    let scene: &StaticSceneHandles = &statics;

    let shape: TopDownShape = self.shape;
    let resolution: u32 = shape.resolution;
    let regions: [Option<[u32; 4]>; 2] = self.draw.get_regions(resolution);
    let shift: Option<(i32, i32)> = match self.draw {
      TopDownDraw::Whole => None,
      TopDownDraw::Shifted { offset, .. } => Some(offset),
    };
    let draw_pass: &'static str = match shift {
      Some(_) => shape.shift_passes[1],
      None => shape.draw_pass,
    };
    // todo: let the movable objects cover the top-down maps (the rain shadow map, the level's surface), which a shadow's
    // cull leaves out since a map is kept until what it holds changes.
    // Each region with the view it is drawn by and its slot of the culls, in the order `commit` added them.
    let cuts: Vec<TopDownRegion<'a>> = regions
      .into_iter()
      .flatten()
      .enumerate()
      .map(|(index, region)| {
        let slot: u32 = self.slots[index];

        (
          &self.views[index],
          region,
          culled.get_args_offset(slot),
          culled.get_layout_draws(scene, slot),
        )
      })
      .collect();
    let args: GraphBuffer = culled.args;

    // Shifted, it is copied first, then the copy laid back in where it now stands under the strips.
    let shifted: Option<ToroidalScrollParameters> = shift.map(|offset| {
      let previous: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
        shape.shift_passes[0],
        resolution,
        resolution,
        SunShadowMaps::FORMAT,
      ));

      add_texture_copy(&mut *graph, shape.shift_passes[0], depth, previous);

      ToroidalScrollParameters {
        previous,
        shift: runtime.push_uniform(&ToroidalScrollUniform::new(offset, resolution)),
      }
    });
    let builder = cuts.iter().fold(
      graph
        .add_raster_pass(draw_pass)
        .depth(GraphDepthAttachment::new(depth, wgpu::LoadOp::Clear(0.0)))
        .buffer(args, GraphBufferAccess::Indirect),
      |builder, (.., layouts)| StaticDraws::declare_layouts(builder, layouts),
    );
    let builder = match &shifted {
      Some(shifted) => builder.parameters(shifted),
      None => builder,
    };

    builder.record(move |context| {
      if let Some(shifted) = &shifted {
        passes.lighting.shadow.record_shift(context, shifted);
      }

      let buffer: &wgpu::Buffer = context.get_buffer(args);

      for (view, region, offset, layouts) in &cuts {
        let args: IndirectArgs<'_> = IndirectArgs {
          buffer,
          offset: *offset,
        };

        match water {
          Some(water) => {
            let parameters: WaterDepthParameters = WaterDepthParameters { water };

            StaticShadowPass::set_region(context, *region);
            let groups: WaterGroups<'_> = WaterGroups {
              view,
              textures,
              layouts: *layouts,
            };

            passes.weather.water.record_depth(context, groups, args, &parameters);
          }
          None => passes.lighting.shadow.record_region(
            context,
            *region,
            StaticLayoutBindings::new(view, layouts, textures),
            args,
            if shape.is_tree_drawn {
              ShadowCasters::All
            } else {
              ShadowCasters::Static
            },
          ),
        }
      }
    });
  }

  /// How far it moved from `drawn` to `center`, as the texels across and down a texel reads its old self from, where
  /// it stays at its height and still overlaps where it stood.
  fn get_shift(&self, drawn: Vec3, center: Vec3) -> Option<(i32, i32)> {
    let texel: f32 = self.shape.width / self.shape.resolution as f32;
    let across: i32 = ((center.x - drawn.x) / texel).round() as i32;
    let down: i32 = ((center.z - drawn.z) / texel).round() as i32;
    let size: i32 = self.shape.resolution.cast_signed();

    (drawn.y == center.y && across.abs() < size && down.abs() < size).then_some((across, down))
  }

  /// The camera a region of a map centred at `center` is drawn by: the whole map's, looking straight down from where
  /// it is seen from, its projection narrowed to the region, so the region's texels land where the whole map's would.
  fn create_view(shape: TopDownShape, center: Vec3, [x, y, width, height]: [u32; 4]) -> CameraView {
    let texel: f32 = shape.width / shape.resolution as f32;
    let half: f32 = shape.width / 2.0;
    let left: f32 = -half + x as f32 * texel;
    let top: f32 = half - y as f32 * texel;
    let view: Mat4 = glam::camera::rh::view::look_at_mat4(center, center - Vec3::Y, -Vec3::Z);

    CameraView {
      position: center,
      view,
      projection: glam::camera::rh::proj::directx::orthographic(
        left,
        left + width as f32 * texel,
        top - height as f32 * texel,
        top,
        shape.depth,
        0.0,
      ),
    }
  }
}
