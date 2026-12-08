use xrf_math::glam;
use xrf_math::glam::{Mat4, Vec2, Vec3};
use xrf_renderer_core::{
  GraphBuffer, GraphBufferAccess, GraphColorAttachment, GraphDeclaration, GraphDepthAttachment, GraphTexture,
  GraphTextureDescriptor, StorageValue, UniformBinding,
};

use crate::camera::camera_frustum::CameraFrustum;
use crate::camera::camera_view::CameraView;
use crate::contract::feature::tracing::render_reflection_probe_resolution::RenderReflectionProbeResolution;
use crate::contract::viewport::render_rect::RenderRect;
use crate::feature::lighting::shadows::static_shadow_pass::StaticShadowPass;
use crate::feature::scene::statics::cull::shadow_cull::ShadowCull;
use crate::feature::scene::statics::cull::shadow_cull_handles::ShadowCullHandles;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::feature::scene::statics::draw::static_draw_bindings::StaticDrawBindings;
use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::feature::scene::statics::gbuffer::static_gbuffer_draw::{StaticGbufferDraw, StaticGbufferPart};
use crate::feature::tracing::reflection_probe::reflection_probe_faces::ReflectionProbeFaces;
use crate::feature::tracing::reflection_probe::reflection_probe_parameters::ReflectionProbeParameters;
use crate::feature::tracing::reflection_probe::reflection_probe_pass::ReflectionProbePass;
use crate::feature::tracing::reflection_probe::reflection_probe_uniform::ReflectionProbeUniform;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::weather::sky::sky_parameters::SkyParameters;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::static_scene_handles::StaticSceneHandles;
use crate::frame::targets::view_targets::ViewTargets;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_ticket::TimeSliceTicket;
use crate::pass::build::indirect_args::IndirectArgs;
use crate::pass::view::camera_uniform::CameraUniform;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::shadow::shadow_frame::ShadowFrame;
use crate::scene::level::view::record::view_record::ViewRecord;
use crate::scene::static_scene::geometry::vertex::static_layout::StaticLayout;

/// The level around the camera as a cube, a face a frame, lit into the prefiltered sky cube's first mip, so a
/// reflection that meets nothing on the screen reads the trees and the hills around it rather than the sky alone.
pub(crate) struct ReflectionProbeCube {
  /// The camera a face is drawn whole and lit by, and the one a band is drawn by.
  face_view: ViewBinding,
  band_view: ViewBinding,
  /// The cull of this frame's draw, a face whole or a band, its one view.
  culls: ShadowCulls,
  /// The faces' G-buffers, while the cube is in use.
  faces: Option<ReflectionProbeFaces>,
  /// The face this frame lights, or last lit, and the sun's direction for it.
  face: u32,
  to_sun: Vec3,
  /// Texels a side the cube's faces are, as the settings ask.
  size: u32,
  /// Whether this frame lights a face, and whether it draws its geometry whole first.
  is_due: bool,
  is_redrawn: bool,
  /// The band this frame draws of the face drawn again, as `commit` took it.
  band_due: Option<u32>,
  /// Whether it stands in the prefiltered cube's first mip this frame, drawn or kept: none while it rests, when the
  /// prefilter fills that mip with the sky.
  is_active: bool,
  /// Where each face was last drawn from and when it was last lit; none before it was drawn.
  drawn: [Option<FaceDrawn>; 6],
  /// The face drawn again band by band into the spare, while one is.
  redraw: Option<FaceRedraw>,
  /// Frames prepared since it was made.
  frame: u32,
  /// What this frame offered.
  offer: Option<(TimeSliceTicket, CubeOffer)>,
}

/// The passes that draw a face whole, a band of one, and that light one again, as the timer names them.
static DRAW_PASSES: [&str; 3] = [
  ReflectionProbePass::CULL_PASS,
  ReflectionProbePass::DRAW_PASS,
  ReflectionProbePass::RESOLVE_PASS,
];
static BAND_PASSES: [&str; 2] = ["reflection_probe band cull", "reflection_probe band"];
static LIGHT_PASSES: [&str; 1] = [ReflectionProbePass::RESOLVE_PASS];

/// Where a face was drawn from: the camera, what the scene held and its size; and the sun's direction and the frame it
/// was last lit with.
#[derive(Clone, Copy)]
struct FaceDrawn {
  position: Vec3,
  contents: usize,
  size: u32,
  to_sun: Vec3,
  lit: u32,
}

/// A face drawn again band by band: which, from where, over what the scene held at its first band, the bands drawn, and
/// the frames a band has waited.
#[derive(Clone, Copy)]
struct FaceRedraw {
  face: u32,
  position: Vec3,
  contents: usize,
  bands: u32,
  waited: u32,
}

/// What a frame offers: a face drawn whole or lit again, from where; or the next band of the face drawn again.
#[derive(Clone, Copy)]
enum CubeOffer {
  Face {
    face: u32,
    is_redrawn: bool,
    position: Vec3,
  },
  Band,
}

impl ReflectionProbeCube {
  /// Texels a side each face's G-buffer is drawn at over the cube's: twice, averaged down, so a thin tree does not
  /// alias out of the probe; never past `DRAWN_MOST`, which bounds what the six G-buffers keep.
  pub(crate) const DRAWN_OVER: u32 = 2;
  pub(crate) const DRAWN_MOST: u32 = 1024;
  /// Metres the faces see from the camera: from past what stands about it, which the screen traces, to the whole of a
  /// level.
  const NEAR: f32 = 15.0;
  const FAR: f32 = 1200.0;
  /// Metres the camera moves before a face is drawn again; the cosine of the angle the sun turns before it is lit
  /// again, and the frames after which it is lit again whatever turned, so the weather's light comes through.
  const MOVED: f32 = 1.0;
  const SUN_TURNED: f32 = 0.9994;
  const REFRESH_FRAMES: u32 = 30;
  /// Bands a face drawn again is drawn in, at most one a frame, and frames a band waits at most.
  const BANDS: u32 = 4;
  const BAND_WAIT_MOST: u32 = 2;
  /// Milliseconds a texel of a face drawn costs, and a face lit again, before the timer measured one.
  const DRAW_SEED: f32 = 1.1e-6;
  const LIGHT_SEED: f32 = 0.01;

  pub(crate) fn new(device: &wgpu::Device, view_layout: &wgpu::BindGroupLayout) -> Self {
    Self {
      face_view: ViewBinding::new(device, view_layout),
      band_view: ViewBinding::new(device, view_layout),
      culls: ShadowCulls::new(device, ["reflection_probe lists", "reflection_probe draw arguments"]),
      faces: None,
      face: 5,
      to_sun: Vec3::Y,
      size: RenderReflectionProbeResolution::R512.get_size(),
      is_due: false,
      is_redrawn: false,
      band_due: None,
      is_active: false,
      drawn: [None; 6],
      redraw: None,
      frame: 0,
      offer: None,
    }
  }

  /// Whether it stands in the prefiltered cube's first mip this frame, a face drawn or all kept as they were.
  pub(crate) fn is_active(&self) -> bool {
    self.is_active
  }

  /// Texels a side a face is drawn at for a cube `size` texels a side.
  pub(crate) fn get_drawn_size(size: u32) -> u32 {
    (size * Self::DRAWN_OVER).min(Self::DRAWN_MOST).max(size)
  }

  /// Draws no face this frame: nothing reads the cube. Its faces, their G-buffers and its cull's lists go, since the
  /// prefilter fills their mip with the sky meanwhile.
  pub(crate) fn rest(&mut self) {
    self.is_due = false;
    self.band_due = None;
    self.offer = None;
    self.is_redrawn = false;
    self.is_active = false;
    self.drawn = [None; 6];
    self.redraw = None;
    self.faces = None;
    self.culls.release();
  }

  /// Offers `scheduler` this frame's face, if one is due: a face drawn again band by band and now whole first, lit from
  /// where it was drawn; then one never drawn at this size, whole; then the next band of the face drawn again, or the
  /// first band of one the camera or the scene left behind, each after the last in turn, seen from where the
  /// viewport's camera stands; else one the sun turned from, then the one lit longest ago past `REFRESH_FRAMES`, lit
  /// again from where they were drawn.
  pub(crate) fn offer(
    &mut self,
    device: &wgpu::Device,
    frame: &ShadowFrame<'_>,
    probe: RenderReflectionProbeResolution,
    scheduler: &mut TimeSliceScheduler,
  ) {
    let size: u32 = probe.get_size();
    let drawn: u32 = Self::get_drawn_size(size);
    let camera: Vec3 = frame.camera.position;
    let to_sun: Vec3 = -frame.sun_direction;
    let texels: f32 = (drawn as f32).powi(2);

    self.frame = self.frame.wrapping_add(1);
    self.is_active = true;
    self.is_due = false;
    self.is_redrawn = false;
    self.band_due = None;
    self.offer = None;

    if self.faces.as_ref().is_none_or(|faces| faces.drawn != drawn) {
      self.faces = Some(ReflectionProbeFaces::new(device, drawn));
      self.drawn = [None; 6];
      self.redraw = None;
    }

    // A face drawn whole into the spare takes its place, and is lit from it at once.
    if let Some(redraw) = self.redraw.filter(|redraw| redraw.bands == Self::BANDS) {
      if let Some(faces) = &mut self.faces {
        faces.swap(redraw.face);
      }

      self.redraw = None;
      self.drawn[redraw.face as usize] = Some(FaceDrawn {
        position: redraw.position,
        contents: redraw.contents,
        size,
        to_sun,
        lit: self.frame,
      });
      self.offer_face(
        scheduler,
        CubeOffer::Face {
          face: redraw.face,
          is_redrawn: false,
          position: redraw.position,
        },
        TimeSliceJob::new_now(&LIGHT_PASSES, Self::LIGHT_SEED, 1.0),
      );

      return;
    }

    let order = || (1..=6).map(|step| (self.face + step) % 6);

    if let Some(face) = order().find(|face| self.drawn[*face as usize].is_none_or(|it| it.size != size)) {
      self.offer_face(
        scheduler,
        CubeOffer::Face {
          face,
          is_redrawn: true,
          position: camera,
        },
        TimeSliceJob::new_now(&DRAW_PASSES, Self::DRAW_SEED, texels),
      );

      return;
    }

    let moved: Option<u32> = order().find(|face| {
      self.drawn[*face as usize].is_some_and(|it: FaceDrawn| {
        it.position.distance(camera) > Self::MOVED || {
          let frustum: CameraFrustum = Self::create_view(*face, it.position).get_frustum();

          frame
            .scene
            .is_changed_since(it.contents, |sphere| frustum.reaches(sphere))
        }
      })
    });
    let scene = frame.scene;
    // A face's redraw started again where what it draws changed meanwhile.
    let redraw: Option<FaceRedraw> = self
      .redraw
      .filter(|redraw| {
        let frustum: CameraFrustum = Self::create_view(redraw.face, redraw.position).get_frustum();

        !scene.is_changed_since(redraw.contents, |sphere| frustum.reaches(sphere))
      })
      .or_else(|| {
        moved.map(|face| FaceRedraw {
          face,
          position: camera,
          contents: scene.get_contents(),
          bands: 0,
          waited: 0,
        })
      });

    self.redraw = redraw;

    if let Some(redraw) = redraw {
      let job: TimeSliceJob = TimeSliceJob::new_waiting(
        &BAND_PASSES,
        Self::DRAW_SEED,
        texels / Self::BANDS as f32,
        redraw.waited,
        Self::BAND_WAIT_MOST,
      );

      self.offer = Some((scheduler.offer(job), CubeOffer::Band));

      return;
    }

    let age = |face: u32| self.drawn[face as usize].map_or(0, |it| self.frame.wrapping_sub(it.lit));
    let turned: Option<u32> = order()
      .find(|face| self.drawn[*face as usize].is_some_and(|it: FaceDrawn| it.to_sun.dot(to_sun) < Self::SUN_TURNED));
    let aged: Option<u32> = (0..6)
      .filter(|face| age(*face) >= Self::REFRESH_FRAMES)
      .max_by_key(|face| age(*face));

    if let Some(face) = turned.or(aged) {
      let position: Vec3 = self.drawn[face as usize].map_or(camera, |it| it.position);

      self.offer_face(
        scheduler,
        CubeOffer::Face {
          face,
          is_redrawn: false,
          position,
        },
        TimeSliceJob::new_now(&LIGHT_PASSES, Self::LIGHT_SEED, 1.0),
      );
    }
  }

  /// Readies what `scheduler` granted of this frame's offer: a face's camera, looking down its axis with the up a cube
  /// texture's face lays its texels by, or a band's, the same narrowed to its rows; a band not granted waits a frame
  /// more. `encoder` takes what readying it writes.
  pub(crate) fn commit(
    &mut self,
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    frame: &ShadowFrame<'_>,
    probe: RenderReflectionProbeResolution,
    scheduler: &TimeSliceScheduler,
  ) {
    let scene = frame.scene;

    self.culls.begin(scene.cull.get_list_bytes());

    let Some((ticket, offer)) = self.offer.take() else {
      return;
    };
    let is_granted: bool = scheduler.is_granted(ticket);
    let size: u32 = probe.get_size();
    let drawn: u32 = Self::get_drawn_size(size);

    match offer {
      CubeOffer::Band => {
        let Some(redraw) = self.redraw.as_mut() else {
          return;
        };

        if !is_granted {
          redraw.waited += 1;

          return;
        }

        let [x, y, width, height] = Self::get_band_region(redraw.bands, drawn);
        let whole: CameraView = Self::create_view(redraw.face, redraw.position);
        let band: CameraView = whole.narrow_to(
          Vec2::new(0.0, 1.0 - (2 * y + height) as f32 / drawn as f32),
          Vec2::new(2.0, 2.0 * height as f32 / drawn as f32),
        );

        let camera: CameraUniform = CameraUniform::new(
          &band,
          RenderRect {
            x: x.cast_signed(),
            y: y.cast_signed(),
            width,
            height,
          },
          frame.switches,
        );

        self
          .culls
          .add(encoder, &scene.cull, &camera.planes, ShadowCull::Cascade);
        self.culls.reserve(device);
        self.band_view.write(encoder, &camera);
        self.band_due = Some(redraw.bands);
        redraw.bands += 1;
        redraw.waited = 0;
      }
      CubeOffer::Face {
        face,
        is_redrawn,
        position,
      } => {
        if !is_granted {
          return;
        }

        let to_sun: Vec3 = -frame.sun_direction;

        let camera: CameraUniform = CameraUniform::new(
          &Self::create_view(face, position),
          RenderRect {
            x: 0,
            y: 0,
            width: drawn,
            height: drawn,
          },
          frame.switches,
        );

        if is_redrawn {
          self
            .culls
            .add(encoder, &scene.cull, &camera.planes, ShadowCull::Cascade);
          self.culls.reserve(device);
        }

        self.face_view.write(encoder, &camera);

        self.face = face;
        self.to_sun = to_sun;
        self.size = size;
        self.is_due = true;
        self.is_redrawn = is_redrawn;
        self.drawn[face as usize] = Some(FaceDrawn {
          position,
          contents: match self.drawn[face as usize] {
            Some(it) if !is_redrawn => it.contents,
            _ => scene.get_contents(),
          },
          size,
          to_sun,
          lit: self.frame,
        });
      }
    }
  }

  /// Forgets that this frame drew its face, where its frame was not submitted: it draws again, and a face drawn band by
  /// band starts again.
  pub(crate) fn abandon_frame(&mut self) {
    if self.is_due {
      self.is_due = false;
      self.drawn[self.face as usize] = None;
    }

    if self.band_due.take().is_some() {
      self.redraw = None;
    }
  }

  /// A band's region of a face `drawn` texels across: every column of its rows, the bands together covering every row.
  fn get_band_region(band: u32, drawn: u32) -> [u32; 4] {
    let (first, last): (u32, u32) = (band * drawn / Self::BANDS, (band + 1) * drawn / Self::BANDS);

    [0, first, drawn, last - first]
  }

  /// Offers `scheduler` a face's draw (`offer`) as `job`.
  fn offer_face(&mut self, scheduler: &mut TimeSliceScheduler, offer: CubeOffer, job: TimeSliceJob) {
    let ticket: TimeSliceTicket = scheduler.offer(job);

    self.offer = Some((ticket, offer));
  }

  /// A face's camera from `position`, looking down its axis with the up a cube texture's face lays its texels by.
  fn create_view(face: u32, position: Vec3) -> CameraView {
    let (forward, up): (Vec3, Vec3) = match face {
      0 => (Vec3::X, Vec3::Y),
      1 => (Vec3::NEG_X, Vec3::Y),
      2 => (Vec3::Y, Vec3::NEG_Z),
      3 => (Vec3::NEG_Y, Vec3::Z),
      4 => (Vec3::Z, Vec3::Y),
      _ => (Vec3::NEG_Z, Vec3::Y),
    };
    let look: Mat4 = glam::camera::rh::view::look_at_mat4(position, position + forward, up);

    CameraView::new(position, look, 90.0, 1.0, Self::NEAR, Self::FAR)
  }

  /// Declares this frame's band of the face drawn again, into the spare G-buffer; then the face's cull and its draw
  /// into the G-buffer it keeps where it is drawn whole, and its resolve into `faces`, the prefiltered cube's first
  /// mip, where this frame lights one.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    sky: &SkyParameters<'a>,
    faces: GraphTexture,
  ) {
    let Some(kept) = &self.faces else {
      return;
    };
    let ViewRecord { passes, lit, .. } = record;
    let size: u32 = self.size;
    let drawn: u32 = kept.drawn;

    if self.band_due.is_none() && !self.is_due {
      return;
    }

    let targets: [GraphTexture; 4] = std::array::from_fn(|target| {
      bindings.import_view(
        &mut *graph,
        ReflectionProbeFaces::FORMATS[target].0,
        &kept.get_arrays()[target],
      )
    });

    if let Some(band) = self.band_due {
      self.add_draw_passes(
        GraphDeclaration::new(graph, bindings, runtime),
        record,
        &self.band_view,
        &BAND_PASSES,
        (Some(band), kept.get_spare_layer()),
        targets,
      );
    }

    if !self.is_due {
      return;
    }

    let layer: u32 = kept.get_face_layer(self.face);

    if self.is_redrawn {
      self.add_draw_passes(
        GraphDeclaration::new(graph, bindings, runtime),
        record,
        &self.face_view,
        &DRAW_PASSES,
        (None, layer),
        targets,
      );
    }

    let [albedo, normal, material, depth]: [GraphTexture; 4] = targets;
    let settings: UniformBinding<ReflectionProbeUniform> = runtime.push_uniform(&ReflectionProbeUniform::new(
      self.to_sun,
      (self.face, layer),
      (size, drawn),
    ));
    let parameters: ReflectionProbeParameters<'_> = ReflectionProbeParameters {
      depth_target: depth,
      albedo_target: albedo,
      normal_target: normal,
      material_target: material,
      material_lut: lit.material_lut,
      lut_sampler: lit.lut_sampler,
      sky_cube_0: sky.sky_cube_0,
      sky_cube_1: sky.sky_cube_1,
      sky_environment_0: sky.sky_environment_0,
      sky_environment_1: sky.sky_environment_1,
      sky_clouds_0: sky.sky_clouds_0,
      sky_clouds_1: sky.sky_clouds_1,
      sky_clamp: sky.sky_clamp,
      sky_repeat: sky.sky_repeat,
      lighting: lit.lighting,
      exposure: StorageValue::new(lit.exposure),
      settings,
      faces,
    };

    graph
      .add_compute_pass(ReflectionProbePass::RESOLVE_PASS)
      .parameters(&parameters)
      .record(move |context| {
        passes
          .tracing
          .reflection_probe
          .record(context, &self.face_view, size, &parameters);
      });
  }

  /// Declares this frame's cull and its draw by `view` into `layer` of the faces' G-buffer `targets`: the whole face,
  /// cleared, or one `band` of it, the first band clearing the rest.
  fn add_draw_passes<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    ViewRecord {
      passes,
      textures,
      statics,
      cull: params,
      ..
    }: ViewRecord<'a>,
    view: &'a ViewBinding,
    names: &'static [&'static str],
    (band, layer): (Option<u32>, u32),
    [albedo, normal, material, depth]: [GraphTexture; 4],
  ) {
    let scene: &StaticSceneHandles = &statics;
    let (cull_pass, draw_pass): (&'static str, &'static str) = (names[0], names[1]);
    // The shadow's cull: every tree row as a mesh whatever its level of detail, no water, nothing hidden early.
    // todo: draw the movable objects into the faces, which the shadow's cull leaves out since a face is kept until what
    // it holds changes; an untraced reflection off the screen misses them until then.
    let culled: ShadowCullHandles = self.culls.add_cull_pass(
      GraphDeclaration::new(&mut *graph, &mut *bindings, runtime),
      scene,
      (&passes.scene.cull, params),
      cull_pass,
    );
    let args: GraphBuffer = culled.args;
    let offset: u64 = self.culls.get_args_offset(0);
    let layouts: [StaticDrawParameters; StaticLayout::COUNT] = self.culls.get_layout_draws(scene, culled, 0);
    let draws: StaticDraws = StaticDraws {
      layouts,
      impostors: scene.get_camera_draws().impostors,
    };
    let drawn: u32 = self.faces.as_ref().map_or(0, |faces| faces.drawn);
    let region: [u32; 4] = band.map_or([0, 0, drawn, drawn], |band| Self::get_band_region(band, drawn));
    let (color_load, depth_load): (wgpu::LoadOp<wgpu::Color>, wgpu::LoadOp<f32>) = match band {
      Some(band) if band > 0 => (wgpu::LoadOp::Load, wgpu::LoadOp::Load),
      _ => (wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), wgpu::LoadOp::Clear(0.0)),
    };
    // The G-buffer pass writes a motion and a relief target too, which nothing reads of a face.
    let motion: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "reflection_probe motion",
      drawn,
      drawn,
      ViewTargets::MOTION,
    ));
    let relief: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "reflection_probe relief",
      drawn,
      drawn,
      ViewTargets::RELIEF,
    ));

    let builder = [albedo, normal, material]
      .into_iter()
      .fold(graph.add_raster_pass(draw_pass), |builder, texture| {
        builder.color(GraphColorAttachment::new(texture, color_load).with_array_layer(layer))
      })
      .color(GraphColorAttachment::new(
        motion,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ))
      .color(GraphColorAttachment::new(
        relief,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ))
      .depth(GraphDepthAttachment::new(depth, depth_load).with_array_layer(layer))
      .buffer(args, GraphBufferAccess::Indirect);

    StaticDraws::declare_layouts(builder, &layouts).record(move |context| {
      let args: IndirectArgs<'_> = IndirectArgs {
        buffer: context.get_buffer(args),
        offset,
      };

      StaticShadowPass::set_region(context, region);

      // The cut-outs' depth, then every surface's shading, in the one pass.
      for part in [StaticGbufferPart::Depth, StaticGbufferPart::Shading] {
        passes.scene.gbuffer.record(
          context,
          StaticDrawBindings::new(view, &draws, textures),
          args,
          StaticGbufferDraw {
            part,
            ..StaticGbufferDraw::default()
          },
        );
      }
    });
  }
}

impl ViewFeature for ReflectionProbeCube {
  fn release(&mut self) {
    self.rest();
  }
}
