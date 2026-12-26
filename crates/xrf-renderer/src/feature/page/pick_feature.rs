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

/// Targets and camera of a view's picks, created on the first pick.
///
/// A pick draws the frame's visible clusters and its helpers again through a narrowed camera into a one-texel target,
/// which is copied to a readback.
#[derive(Default)]
pub(crate) struct PickFeature {
  target: Option<PickTarget>,
  view: Option<ViewBinding>,
}

impl PickFeature {
  /// Prepares the target and `camera` of a pick and returns its readback slot, or `None` while every readback is in
  /// flight.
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

  /// Adds the passes of a pick into its readback slot, after every cull of the frame.
  ///
  /// They draw the visible clusters, skipping translucent surfaces when the pick goes through them, then the helpers'
  /// widened wires and whole icons, and copy the texel to its readback.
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

  /// Requests the texel of a pick whose frame was just submitted.
  pub(crate) fn request(&self, slot: usize) {
    if let Some(target) = &self.target {
      target.request(slot);
    }
  }

  /// Takes a pick's texel once it is back. A view created after the pick has no readback for it and answers that it met
  /// nothing.
  pub(crate) fn take(&self, slot: usize) -> Option<XrfResult<[u32; 4]>> {
    match &self.target {
      Some(target) => target.take(slot),
      None => Some(Ok([0; 4])),
    }
  }
}

impl ViewFeature for PickFeature {
  /// Drops the pick copied by the current frame.
  fn abandon_frame(&mut self) {
    if let Some(target) = &self.target {
      target.abandon();
    }
  }
}
