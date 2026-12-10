//! The static level the benches draw, made here: 4,096 clusters of a sector's walls, 4 m a side and turned every way out
//! to 120 m ahead of the eye, and as many of a tree's leaf cards, 1.5 m a side and cut out of their texture, each with
//! vertices and indices of its own, drawn in no order, as a cull lists them.

use std::collections::BTreeMap;

use xrf_math::glam;
use xrf_math::glam::{Mat4, Vec2, Vec3, Vec4};
use xrf_renderer_core::{PipelineCache, RenderPipelineDescription, ShaderPermutation, ShaderSource};

use crate::cluster_sheets::ClusterSheets;
use crate::gpu::{GpuPassTimer, RasterTarget, ShaderRecord, ShippedBindings, ShippedShader};

/// Clusters of each kind drawn.
pub(crate) const CLUSTERS: u32 = 4096;
/// The surface flags the shader reads (`shaders/static/records.wgsl`).
const HAS_BASE: u32 = 1;
const IS_CUT_OUT: u32 = 32;

/// Who draws the clusters, the frame's depth or a shadow's, which the shipped module is built apart for.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum ClusterUse {
  Frame,
  Shadow,
}

/// The inspections' code left out, as the game draws.
impl ShaderPermutation for ClusterUse {
  fn list_constants(&self) -> Vec<(&'static str, f64)> {
    vec![
      ("IS_SHADOW_DRAW", f64::from(u8::from(*self == Self::Shadow))),
      ("IS_INSPECTED", 0.0),
    ]
  }

  fn get_wgsl_overrides() -> String {
    String::new()
  }
}

/// A camera the clusters are drawn by, into a target `size` texels across and down.
#[derive(Clone, Copy)]
pub(crate) struct ClusterView {
  pub view: Mat4,
  pub projection: Mat4,
  pub size: [u32; 2],
}

impl ClusterView {
  /// The frame's, from among the clusters and looking along them.
  pub(crate) fn look_ahead() -> Self {
    let [width, height] = RasterTarget::FRAME;

    Self {
      view: glam::camera::rh::view::look_at_mat4(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y),
      projection: glam::camera::rh::proj::directx::perspective(1.0, width as f32 / height as f32, 500.0, 0.1),
      size: RasterTarget::FRAME,
    }
  }

  /// The camera as a shader reads it, standing still since the frame before.
  pub(crate) fn declare_camera(&self, code: &str) -> ShaderRecord {
    let Self {
      view,
      projection,
      size: [width, height],
    } = *self;
    let view_projection: Mat4 = projection * view;

    ShippedShader::declare_record(code, "Camera")
      .with("view_projection", &[view_projection])
      .with("inverse_view_projection", &[view_projection.inverse()])
      .with("view", &[view])
      .with("projection", &[projection])
      .with("inverse_projection", &[projection.inverse()])
      .with("position", &[view.inverse().w_axis])
      .with("viewport", &[Vec4::new(width as f32, height as f32, 0.0, 0.0)])
      .with("motion_current", &[view_projection])
      .with("motion_previous", &[view_projection])
  }
}

/// Which of the level's surfaces a draw takes: the vertex entry its layout is read by, and its depth's fragment entries.
#[derive(Clone, Copy)]
pub(crate) struct Surfaces {
  vertex: &'static str,
  /// What the frame's depth draw cuts it by, and what a shadow's does, none where that writes depth alone.
  fragment: &'static str,
  shadow_fragment: Option<&'static str>,
  /// Metres a cluster's sheet is a side.
  pub side: f32,
  /// What a short of its base coordinate is out of.
  pub coordinate: f32,
  flags: u32,
}

impl Surfaces {
  pub(crate) const WALLS: Self = Self {
    vertex: "vs_baked",
    fragment: "fs_depth_opaque",
    shadow_fragment: None,
    side: 4.0,
    coordinate: 1024.0,
    flags: HAS_BASE,
  };
  pub(crate) const LEAVES: Self = Self {
    vertex: "vs_tree",
    fragment: "fs_depth_cut_out",
    shadow_fragment: Some("fs_shadow_cut_out"),
    side: 1.5,
    coordinate: 2048.0,
    flags: HAS_BASE | IS_CUT_OUT,
  };
}

/// The clusters of one kind of surface, ready to draw.
pub(crate) struct StaticClusters {
  pipeline: wgpu::RenderPipeline,
  bindings: ShippedBindings,
}

impl StaticClusters {
  const MODULE: &'static str = "static/gbuffer";

  /// The level's clusters of `surfaces`, standing about the eye.
  pub(crate) fn new(timer: &GpuPassTimer, surfaces: Surfaces, cluster_use: ClusterUse, view: ClusterView) -> Self {
    Self::draw(
      timer,
      surfaces,
      cluster_use,
      view,
      &ClusterSheets::stand(surfaces, CLUSTERS),
    )
  }

  /// Flat ground at `height`, one cluster of it, as the frame's depth draws it.
  pub(crate) fn new_ground(timer: &GpuPassTimer, view: ClusterView, height: f32) -> Self {
    Self::draw(
      timer,
      Surfaces::WALLS,
      ClusterUse::Frame,
      view,
      &ClusterSheets::lay(height),
    )
  }

  fn draw(
    timer: &GpuPassTimer,
    surfaces: Surfaces,
    cluster_use: ClusterUse,
    view: ClusterView,
    sheets: &ClusterSheets,
  ) -> Self {
    let code: String = ShippedShader
      .compose(Self::MODULE)
      .expect("the shipped static draws compose");
    let leaf: wgpu::TextureView = ShippedBindings::create_picture(timer, [256; 2], |x, y| {
      let blade: Vec2 = (Vec2::new(x as f32, y as f32) / 32.0).fract() - 0.5;

      [128, if blade.length() < 0.4 { 255 } else { 0 }]
    });
    let mut buffers: BTreeMap<&'static str, wgpu::Buffer> = sheets.fill(timer, &code, surfaces.flags);

    buffers.insert(
      "camera",
      ShippedBindings::create_buffer(timer, "camera", view.declare_camera(&code).get_bytes()),
    );

    let bindings: ShippedBindings = ShippedBindings::new(
      timer,
      &code,
      wgpu::ShaderStages::VERTEX_FRAGMENT,
      &buffers,
      &BTreeMap::from([("textures", leaf)]),
    );
    let description: RenderPipelineDescription =
      RenderPipelineDescription::new("static depth", Self::MODULE, surfaces.vertex)
        .with_permutation(&cluster_use)
        .with_bind_group_layouts(&bindings.list_layouts())
        .with_primitive(wgpu::PrimitiveState {
          // Both faces cast.
          cull_mode: (cluster_use == ClusterUse::Frame).then_some(wgpu::Face::Back),
          ..Default::default()
        })
        .with_depth_stencil(wgpu::DepthStencilState {
          format: RasterTarget::DEPTH,
          depth_write_enabled: Some(true),
          depth_compare: Some(wgpu::CompareFunction::Greater),
          stencil: Default::default(),
          bias: Default::default(),
        });
    let fragment: Option<&'static str> = match cluster_use {
      ClusterUse::Frame => Some(surfaces.fragment),
      ClusterUse::Shadow => surfaces.shadow_fragment,
    };
    let pipeline: wgpu::RenderPipeline = PipelineCache::new()
      .get_render_pipeline(
        &timer.device,
        &ShippedShader,
        &match fragment {
          Some(fragment) => description.with_fragment(fragment),
          None => description,
        },
      )
      .expect("the shipped static draws compile");

    Self { pipeline, bindings }
  }

  /// Draws the first `clusters` of them.
  pub(crate) fn record(&self, pass: &mut wgpu::RenderPass<'_>, clusters: u32) {
    self.bindings.bind(pass);
    pass.set_pipeline(&self.pipeline);
    pass.draw(0..ClusterSheets::VERTICES, 0..clusters);
  }
}
