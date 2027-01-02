//! Generated static level that the benches draw: 4,096 clusters of a sector's walls, 4 m a side and turned every way
//! out to 120 m ahead of the eye, and as many of cut-out leaf cards, 1.5 m a side. Each has its own vertices and
//! indices, and they are drawn unsorted, as a cull lists them.

use xrf_collections::BTreeMap;
use xrf_math::glam;
use xrf_math::glam::{Mat4, Vec2, Vec3, Vec4};
use xrf_renderer_core::{PipelineCache, RenderPipelineDescription, ShaderPermutation, ShaderSource};

use crate::cluster_sheets::ClusterSheets;
use crate::gpu::{GpuPassTimer, RasterTarget, ShaderRecord, ShippedBindings, ShippedShader};

/// Clusters drawn of each kind.
pub(crate) const CLUSTERS: u32 = 4096;
/// Surface flags the shader reads (`shaders/static/records.wgsl`).
const HAS_BASE: u32 = 1;
const IS_CUT_OUT: u32 = 32;

/// Draw that uses the clusters, the frame's depth or a shadow's. The shipped module is compiled separately for each.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum ClusterUse {
  Frame,
  Shadow,
}

/// Leaves out the inspections' code, as a shipped app does.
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

/// Camera the clusters are drawn by, into a target `size` texels across and down.
#[derive(Clone, Copy)]
pub(crate) struct ClusterView {
  pub view: Mat4,
  pub projection: Mat4,
  pub size: [u32; 2],
}

impl ClusterView {
  /// Returns the frame's camera, among the clusters and looking along them.
  pub(crate) fn look_ahead() -> Self {
    let [width, height] = RasterTarget::FRAME;

    Self {
      view: glam::camera::rh::view::look_at_mat4(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y),
      projection: glam::camera::rh::proj::directx::perspective(1.0, width as f32 / height as f32, 500.0, 0.1),
      size: RasterTarget::FRAME,
    }
  }

  /// Returns the camera's shader record, unmoved since the frame before.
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

/// Kind of the level's surfaces a draw takes, with the vertex entry for its layout and the fragment entries of its
/// depth.
#[derive(Clone, Copy)]
pub(crate) struct Surfaces {
  vertex: &'static str,
  /// Entry that cuts out the frame's depth, and the shadow's, `None` when that writes depth alone.
  fragment: &'static str,
  shadow_fragment: Option<&'static str>,
  /// Side of a cluster's sheet, in metres.
  pub side: f32,
  /// Divisor of the base coordinate's shorts.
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

/// Clusters of one kind of surface, ready to draw.
pub(crate) struct StaticClusters {
  pipeline: wgpu::RenderPipeline,
  bindings: ShippedBindings,
}

impl StaticClusters {
  const MODULE: &'static str = "static/gbuffer";

  /// Creates the level's clusters of `surfaces`, standing about the eye.
  pub(crate) fn new(timer: &GpuPassTimer, surfaces: Surfaces, cluster_use: ClusterUse, view: ClusterView) -> Self {
    Self::draw(
      timer,
      surfaces,
      cluster_use,
      view,
      &ClusterSheets::stand(surfaces, CLUSTERS),
    )
  }

  /// Creates flat ground at `height` as one cluster, for the frame's depth.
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
          // Both faces cast a shadow.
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
