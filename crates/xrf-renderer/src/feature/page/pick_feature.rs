use xrf_error::XrfResult;
use xrf_renderer_core::{
  FrameGraph, GraphBindings, GraphBuffer, GraphBufferAccess, GraphColorAttachment, GraphDepthAttachment, GraphTexture,
  GraphTextureAccess,
};

use crate::feature::page::pick_glass::PickGlass;
use crate::feature::scene::statics::draw::static_draw_bindings::StaticDrawBindings;
use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::readback::pick_pass::PickPass;
use crate::frame::readback::pick_target::PickTarget;
use crate::pass::view::camera_uniform::CameraUniform;
use crate::pass::view::view_binding::ViewBinding;

/// What a view's picks are drawn into and read back from: the one-texel target with its readbacks, and the narrowed
/// camera the frame's visible clusters and its helpers' wires and icons are drawn again through, both made on the first
/// pick.
#[derive(Default)]
pub(crate) struct PickFeature {
  target: Option<PickTarget>,
  view: Option<ViewBinding>,
}

impl PickFeature {
  /// Readies a pick's `camera` and target, and answers the readback it will be copied into; none while every readback
  /// is on its way.
  pub(crate) fn ready(
    &mut self,
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    camera: &CameraUniform,
    view_layout: &wgpu::BindGroupLayout,
  ) -> Option<usize> {
    let slot: usize = self
      .target
      .get_or_insert_with(|| PickTarget::new(device))
      .find_free_readback()?;

    self
      .view
      .get_or_insert_with(|| ViewBinding::new(device, view_layout))
      .write(encoder, camera);

    Some(slot)
  }

  /// Adds a pick into its readback slot: the frame's visible clusters drawn again into its texel, through its narrowed
  /// camera, after every cull of the frame, passing the translucent surfaces by where it is through, then the helpers'
  /// wires wide and icons whole over them; then the texel copied out into its readback.
  pub(crate) fn add_passes<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    bindings: &mut GraphBindings<'a>,
    pick: PickPass<'a, '_>,
  ) {
    let (Some(target), Some(view)) = (&self.target, &self.view) else {
      return;
    };
    let PickPass {
      gbuffer,
      helper_pick,
      textures,
      scene,
      helpers,
      slot,
      is_through,
    } = pick;
    let color: GraphTexture = bindings.import_view(graph, "pick", &target.color);
    let depth: GraphTexture = bindings.import_view(graph, "pick depth", &target.depth);
    let draws: StaticDraws = scene.get_camera_draws();
    let args: [GraphBuffer; 2] = [scene.args, scene.late];

    draws
      .declare_impostored(
        graph
          .add_raster_pass("static pick")
          .color(GraphColorAttachment::new(
            color,
            wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
          ))
          .depth(GraphDepthAttachment::new(depth, wgpu::LoadOp::Clear(0.0)))
          .buffer(args[0], GraphBufferAccess::Indirect)
          .buffer(args[1], GraphBufferAccess::Indirect),
      )
      .record(move |context| {
        let args: [&wgpu::Buffer; 2] = args.map(|args| context.get_buffer(args));

        gbuffer.pick(
          context,
          StaticDrawBindings::new(view, &draws, textures),
          &args,
          PickGlass::of(is_through),
        );

        helper_pick.draw(context.get_pass(), view, helpers);
      });

    graph
      .add_encoder_pass("pick copy")
      .texture(color, GraphTextureAccess::CopySource)
      .keep()
      .record(move |context| target.copy_out(context.get_encoder(), slot));
  }

  /// Asks for a pick's texel back, its frame just submitted.
  pub(crate) fn request(&self, slot: usize) {
    if let Some(target) = &self.target {
      target.request(slot);
    }
  }

  /// A pick's texel once it is back; a view made since the pick has no readback for it, and it met nothing still drawn.
  pub(crate) fn take(&self, slot: usize) -> Option<XrfResult<[u32; 4]>> {
    match &self.target {
      Some(target) => target.take(slot),
      None => Some(Ok([0; 4])),
    }
  }
}

impl ViewFeature for PickFeature {
  /// Drops the pick the frame copied out.
  fn abandon_frame(&mut self) {
    if let Some(target) = &self.target {
      target.abandon();
    }
  }
}
