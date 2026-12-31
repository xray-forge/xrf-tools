use xrf_math::glam;
use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::{CameraView, RenderRect, VertexLayout};
use xrf_renderer_core::{
  FrameEncoder, GraphBuffer, GraphBufferAccess, GraphDeclaration, GraphDepthAttachment, GraphTexture,
  GraphTextureDescriptor, UniformBinding,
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
use crate::feature::scene::statics::static_scene_handles::StaticSceneHandles;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::weather::water::draw::water_depth_parameters::WaterDepthParameters;
use crate::feature::weather::water::draw::water_groups::WaterGroups;
use crate::feature::weather::water::water_uniform::WaterUniform;
use crate::frame::targets::texture_copy::add_texture_copy;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;
use crate::pass::build::indirect_args::IndirectArgs;
use crate::pass::toroidal_scroll::toroidal_scroll_parameters::ToroidalScrollParameters;
use crate::pass::toroidal_scroll::toroidal_scroll_uniform::ToroidalScrollUniform;
use crate::pass::view::camera_uniform::CameraUniform;
use crate::pass::view::view_binding::ViewBinding;

/// Depth map of a square of the level around the camera seen straight down: the height of the first thing over each
/// column.
///
/// It moves in whole steps. A map that only moved, at the same height, is shifted and draws only the strips it newly
/// covers; otherwise it is drawn whole, from the level's shadow casters.
pub(crate) struct TopDownMap {
  /// Reversed depth: one at the height it is seen from, zero where nothing stands.
  pub depth: wgpu::TextureView,
  /// Views of the regions drawn this frame, the whole map or its strips, and their slots of the shadow culls, in the
  /// order of `get_regions`.
  views: [ViewBinding; 2],
  slots: [u32; 2],
  /// Centre and scene contents of its last draw; `None` before the first.
  drawn: Option<(Vec3, usize)>,
  /// Whether this frame draws it, as `commit` took it, and how.
  is_due: bool,
  draw: TopDownDraw,
  /// Draw offered this frame, and the turn it is offered on.
  offer: Option<TopDownOffer>,
  turn: TimeSliceTurn,
  /// Frames since its last draw, which a change of the scene's contents alone waits out.
  since: u32,
  shape: TopDownShape,
}

/// A region drawn by the map's pass: its view, its region, the offset of its draw arguments, and its draws.
type TopDownRegion<'a> = (
  &'a ViewBinding,
  [u32; 4],
  u64,
  [StaticDrawParameters; VertexLayout::COUNT],
);

/// A draw a map offers: its centre, the scene's contents, and how it is drawn.
#[derive(Clone, Copy, Debug)]
struct TopDownOffer {
  center: Vec3,
  contents: usize,
  draw: TopDownDraw,
}

/// Way a map due this frame is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
enum TopDownDraw {
  Whole,
  /// Shifted by `offset`, the texels across and down to a texel's old position, with its newly covered strips drawn.
  Shifted {
    offset: (i32, i32),
    strips: [Option<[u32; 4]>; 2],
  },
}

impl TopDownDraw {
  /// Returns the regions to cull and draw in a map `resolution` texels across: the whole map, or its strips.
  fn get_regions(self, resolution: u32) -> [Option<[u32; 4]>; 2] {
    match self {
      Self::Whole => [Some([0, 0, resolution, resolution]), None],
      Self::Shifted { strips, .. } => strips,
    }
  }
}

impl TopDownMap {
  /// Most frames a map drawn before waits for a draw it wants.
  pub(crate) const WAIT_MOST: u32 = 8;
  /// Cost of shifting the whole map, as a share of drawing its texels.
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

  /// Returns its shape.
  pub(crate) fn get_shape(&self) -> TopDownShape {
    self.shape
  }

  /// Makes the map `width` metres across with a step of 64 texels; a change draws it again.
  pub(crate) fn fit_width(&mut self, width: f32) {
    if width == self.shape.width {
      return;
    }

    self.shape.width = width;
    self.shape.step = width / self.shape.resolution as f32 * 64.0;
    self.drawn = None;
  }

  /// Returns whether this frame draws it, as `commit` took it.
  pub(crate) fn is_due(&self) -> bool {
    self.is_due
  }

  /// Returns whether it holds a draw, this frame's included.
  pub(crate) fn is_drawn(&self) -> bool {
    self.drawn.is_some()
  }

  /// Returns its centre in `x` and `z`, its half width, and the height it is seen from.
  ///
  /// Before the first draw that height is far below everything, so nothing is covered.
  pub(crate) fn get_window(&self) -> Vec4 {
    match self.drawn {
      Some((center, _)) => Vec4::new(center.x, center.z, self.shape.width / 2.0, center.y),
      None => Self::get_unmade_window(self.shape),
    }
  }

  /// Returns the window of a map of `shape` not drawn yet: centred at the origin and seen from far below.
  pub(crate) fn get_unmade_window(shape: TopDownShape) -> Vec4 {
    Vec4::new(0.0, 0.0, shape.width / 2.0, -1e9)
  }

  /// Returns the strips a map `resolution` texels across newly covers after moving by `(across, down)` texels.
  ///
  /// The first holds whole columns and the second the rows of the other columns, each as x, y, width and height in
  /// texels.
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

  /// Centres the map over the camera in whole steps and offers a draw to `scheduler` when it moved or the scene changed
  /// under it.
  ///
  /// The first draw is due at once, and a later one within `WAIT_MOST` frames, since the map covers a margin past a
  /// step. A map that only moved is offered shifted, with its new strips drawn.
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

  /// Readies the draw `offer` offered, when `scheduler` granted it, with a view of `culls` for each region.
  ///
  /// One not granted waits another frame.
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
    // It is drawn whole or not at all: with too few slots left, it is owed the next frame.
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

  /// Forgets its contents after a camera cut, so it is drawn whole at once; until then its window covers nothing.
  pub(crate) fn cut(&mut self) {
    self.drawn = None;
  }

  /// Forgets this frame's draw, for a frame that was not submitted.
  pub(crate) fn abandon_frame(&mut self) {
    if self.is_due {
      self.is_due = false;
      self.drawn = None;
    }
  }

  /// Adds its draw into `depth` when `commit` took it: whole, or shifted from a copy of itself with its strips drawn
  /// over.
  ///
  /// It draws the level's shadow casters or, for a water map, the water with its waves lifted by `water`.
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
    // todo: let the movable objects cover the top-down maps (the rain shadow map, the level's surface). A shadow's cull
    // leaves them out, since a map is kept until its contents change.
    //
    // Each region with its view and its slot of the culls, in the order `commit` added them.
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

    // A shifted map is copied first, then the copy is drawn back at its new position under the strips.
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

  /// Returns the texels across and down it moved from `drawn` to `center`, or `None` when its height changed or it no
  /// longer overlaps its old place.
  fn get_shift(&self, drawn: Vec3, center: Vec3) -> Option<(i32, i32)> {
    let texel: f32 = self.shape.width / self.shape.resolution as f32;
    let across: i32 = ((center.x - drawn.x) / texel).round() as i32;
    let down: i32 = ((center.z - drawn.z) / texel).round() as i32;
    let size: i32 = self.shape.resolution.cast_signed();

    (drawn.y == center.y && across.abs() < size && down.abs() < size).then_some((across, down))
  }

  /// Creates the camera of a region of a map centred at `center`, looking straight down.
  ///
  /// Its projection is the whole map's narrowed to the region, so the texels land in the same places.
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
