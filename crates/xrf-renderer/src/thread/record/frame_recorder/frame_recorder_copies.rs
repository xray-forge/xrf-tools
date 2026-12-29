use xrf_renderer_core::{
  GraphColorAttachment, GraphTexture, GraphTextureAccess, GraphTextureDescriptor, UniformBinding,
};

use super::FrameRecorder;
use crate::feature::image::present::present_parameters::PresentParameters;
use crate::feature::image::present::present_pass::PresentPass;
use crate::feature::image::present::present_uniform::PresentUniform;
use crate::feature::page::overlay::overlay_draw::OverlayDraw;
use crate::feature::page::overlay::overlay_parameters::OverlayParameters;
use crate::feature::page::overlay::overlay_pass::OverlayPass;
use crate::frame::jitter_guard::JitterGuard;
use crate::frame::view_id::ViewId;
use crate::scene::level::page::helpers::view::helper_draws::HelperDraws;
use crate::thread::copies::frame_copies::FrameCopies;
use crate::thread::copies::readback::finished_frame_options::FinishedFrameOptions;
use crate::thread::copies::readback::frame_readback::FrameReadback;
use crate::view::record::scene_output::SceneOutput;

impl<'a> FrameRecorder<'_, 'a> {
  /// Declares the copies of finished frames for screenshots, capture shots, sequences and recordings.
  ///
  /// Each frame is first presented into a texture of its own. A viewport that drew no scene is skipped.
  pub(crate) fn declare_copies(&mut self, copies: &'a FrameCopies) {
    for readback in copies.list_readbacks() {
      self.declare_readback(readback);
    }
  }

  /// Declares one `readback`: its frame presented apart, then a pass that copies it, and the view's own target if it
  /// names one, into their buffers.
  fn declare_readback(&mut self, readback: FrameReadback<'a>) {
    let FrameReadback {
      view,
      finished,
      copy_label,
      picture,
      plane,
    } = readback;
    let Some(FinishedFrame { texture, output }) = self.declare_finished_frame(view, finished) else {
      return;
    };
    let mut builder = self
      .graph
      .add_encoder_pass(copy_label)
      .texture(texture, GraphTextureAccess::CopySource);

    if let Some(plane) = plane {
      builder = builder
        .tag(plane.target.get_jitter_tag())
        .texture(plane.target.get_texture(&output), GraphTextureAccess::CopySource);
    }

    builder.keep().record(move |context| {
      let picture_texture: &wgpu::Texture = context.get_texture(texture).texture;

      picture.encode(context.get_encoder(), picture_texture, wgpu::TextureAspect::All);

      if let Some(plane) = plane {
        let plane_texture: &wgpu::Texture = context.get_texture(plane.target.get_texture(&output)).texture;

        plane
          .copy
          .encode(context.get_encoder(), plane_texture, plane.target.get_aspect());
      }
    });
  }

  /// Declares the present of a view's frame into a texture of its own, without overlays or selection outline.
  ///
  /// Returns `None` when the view drew no scene.
  fn declare_finished_frame(&mut self, id: ViewId, options: FinishedFrameOptions) -> Option<FinishedFrame> {
    let FinishedFrameOptions {
      label,
      size,
      format,
      is_helped,
    } = options;
    let output: SceneOutput = *self.outputs.get(&id)?;
    let (_, view, binding) = self.viewports.get(&id.get_viewport())?.get_view(id)?;
    let helpers: Option<HelperDraws<'a>> = is_helped.then(|| view.get_helper_draws());
    let shown: PresentUniform = if is_helped {
      view.get_present_uniform().for_helped_screenshot(size)
    } else {
      view.get_present_uniform().for_screenshot(size)
    };
    let uniform: UniformBinding<PresentUniform> = self.runtime.push_uniform(&shown);
    let parameters: PresentParameters<'a> = PresentParameters {
      present: uniform,
      ..self.get_present_parameters(&output)
    };
    // The helpers are tested against the frame's depth and placed by the capture's size, as they are in a window.
    let overlay_parameters: Option<OverlayParameters> = is_helped.then_some(OverlayParameters {
      depth_target: output.targets.depth,
      present: uniform,
      lighting: output.lighting,
    });
    let (width, height) = size;
    let texture: GraphTexture = self
      .graph
      .create_texture(GraphTextureDescriptor::new_2d(label, width, height, format));
    let (present, overlay): (&'a PresentPass, &'a OverlayPass) = (&self.gpu.present, &self.gpu.overlay);
    let builder = JitterGuard::PRESENT_READS
      .into_iter()
      .fold(self.graph.add_raster_pass(label), |builder, tag| builder.tag(tag))
      .parameters(&parameters);
    let builder = match &overlay_parameters {
      Some(overlay_parameters) => builder.parameters(overlay_parameters),
      None => builder,
    };

    builder
      .color(GraphColorAttachment::new(
        texture,
        wgpu::LoadOp::Clear(wgpu::Color::BLACK),
      ))
      .record(move |context| {
        present.draw(context, format, binding, &parameters);

        if let (Some(parameters), Some(helpers)) = (&overlay_parameters, helpers) {
          overlay.draw(
            context,
            format,
            OverlayDraw {
              view: binding,
              parameters,
              overlays: None,
              helpers,
            },
          );
        }
      });

    Some(FinishedFrame { texture, output })
  }
}

/// Finished frame presented into its own texture, with its view's output.
struct FinishedFrame {
  texture: GraphTexture,
  output: SceneOutput,
}
