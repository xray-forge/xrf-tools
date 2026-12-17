use xrf_renderer_contract::RenderViewportId;
use xrf_renderer_core::{
  GraphColorAttachment, GraphTexture, GraphTextureAccess, GraphTextureDescriptor, UniformBinding,
};

use super::FrameRecorder;
use crate::capture::record::record_shot::RecordShot;
use crate::capture::sequence::sequence_shot::SequenceShot;
use crate::feature::image::present::present_parameters::PresentParameters;
use crate::feature::image::present::present_pass::PresentPass;
use crate::feature::image::present::present_uniform::PresentUniform;
use crate::frame::jitter_guard::JitterGuard;
use crate::frame::readback::frame_capture::FrameCapture;
use crate::pass::window::overlay_draw::OverlayDraw;
use crate::pass::window::overlay_parameters::OverlayParameters;
use crate::pass::window::overlay_pass::OverlayPass;
use crate::scene::level::page::helpers::view::helper_draws::HelperDraws;
use crate::thread::copies::frame_copies::FrameCopies;
use crate::view::record::scene_output::SceneOutput;
use crate::view::view_id::ViewId;

impl<'a> FrameRecorder<'_, 'a> {
  /// Declares what `copies` takes of the viewports' frames themselves: screenshots, captures' shots, sequences' frames
  /// and recordings' frames, each presented into a texture of its own first. A viewport that drew no scene gives none.
  pub(crate) fn declare_copies(&mut self, copies: &'a FrameCopies) {
    for copy in copies.captures.iter().filter(|copy| copy.capture.is_screenshot()) {
      self.declare_screenshot(copy.viewport, &copy.capture);
    }

    for copy in &copies.shots {
      self.declare_capture_shot(copy.viewport, &copy.capture);
    }

    for copy in &copies.sequences {
      self.declare_sequence_shot(copy.viewport, &copy.shot);
    }

    for copy in &copies.records {
      self.declare_record_shot(copy.viewport, &copy.shot);
    }
  }

  /// Declares a viewport's screenshot: its frame at its whole size, as its window shows it but without its overlays or
  /// its selection's outline, its helpers drawn over it where it asks.
  fn declare_screenshot(&mut self, id: RenderViewportId, capture: &'a FrameCapture) {
    let Some(FinishedFrame { texture, .. }) = self.declare_finished_frame(
      ViewId::Own(id),
      FinishedFrameOptions {
        label: "screenshot",
        size: capture.get_size(),
        format: capture.get_format(),
        is_helped: capture.is_helped(),
      },
    ) else {
      return;
    };

    self
      .graph
      .add_encoder_pass("screenshot copy")
      .texture(texture, GraphTextureAccess::CopySource)
      .keep()
      .record(move |context| {
        let texture: &wgpu::Texture = context.get_texture(texture).texture;

        capture.encode(context.get_encoder(), texture);
      });
  }

  /// Declares a capture's shot: the frame its capture drew at the shot's drawn size, copied out with its depth, which a
  /// map tile's coverage is read from.
  fn declare_capture_shot(&mut self, id: RenderViewportId, capture: &'a FrameCapture) {
    let Some(FinishedFrame { texture, output }) = self.declare_finished_frame(
      ViewId::Capture(id),
      FinishedFrameOptions {
        label: "capture shot",
        size: capture.get_size(),
        format: capture.get_format(),
        is_helped: false,
      },
    ) else {
      return;
    };
    let depth: GraphTexture = output.targets.depth;

    // The depth is taken as drawn for a tool.
    self
      .graph
      .add_encoder_pass("capture shot copy")
      .tag(JitterGuard::READS_DEPTH)
      .texture(texture, GraphTextureAccess::CopySource)
      .texture(depth, GraphTextureAccess::CopySource)
      .keep()
      .record(move |context| {
        let picture: &wgpu::Texture = context.get_texture(texture).texture;
        let depth: &wgpu::Texture = context.get_texture(depth).texture;
        let encoder: &mut wgpu::CommandEncoder = context.get_encoder();

        capture.encode(encoder, picture);
        capture.encode_coverage(encoder, depth);
      });
  }

  /// Declares a sequence's frame: its viewport's frame at its whole size, as a screenshot is, copied out with the
  /// G-buffer's material target, whose alpha holds the G-buffer flags.
  fn declare_sequence_shot(&mut self, id: RenderViewportId, shot: &'a SequenceShot) {
    let Some(FinishedFrame { texture, output }) = self.declare_finished_frame(
      ViewId::Own(id),
      FinishedFrameOptions {
        label: "sequence frame",
        size: shot.get_picture().get_size(),
        format: shot.get_picture().get_format(),
        is_helped: false,
      },
    ) else {
      return;
    };
    let material: GraphTexture = output.targets.material;

    // The G-buffer flags are taken as drawn for a tool.
    self
      .graph
      .add_encoder_pass("sequence frame copy")
      .tag(JitterGuard::READS_MATERIAL)
      .texture(texture, GraphTextureAccess::CopySource)
      .texture(material, GraphTextureAccess::CopySource)
      .keep()
      .record(move |context| {
        let picture: &wgpu::Texture = context.get_texture(texture).texture;
        let material: &wgpu::Texture = context.get_texture(material).texture;
        let encoder: &mut wgpu::CommandEncoder = context.get_encoder();

        shot.get_picture().encode(encoder, picture);
        shot.encode_gbuffer_flags(encoder, material);
      });
  }

  /// Declares a recording frame: the viewport's frame at the recording's size, as a screenshot is, copied into the
  /// recording's buffer. Its two passes form the recording's span in the frame timings.
  fn declare_record_shot(&mut self, id: RenderViewportId, shot: &'a RecordShot) {
    let Some(FinishedFrame { texture, .. }) = self.declare_finished_frame(
      ViewId::Own(id),
      FinishedFrameOptions {
        label: "record frame",
        size: shot.get_size(),
        format: RecordShot::FORMAT,
        is_helped: false,
      },
    ) else {
      return;
    };

    self
      .graph
      .add_encoder_pass("record frame copy")
      .texture(texture, GraphTextureAccess::CopySource)
      .keep()
      .record(move |context| {
        let texture: &wgpu::Texture = context.get_texture(texture).texture;

        shot.encode(context.get_encoder(), texture);
      });
  }

  /// Declares the frame the view `id` drew presented into a texture of its own as `options` ask, without overlays
  /// or selection outline; none where it drew no scene.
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
    // The helpers are read against the frame's depth, placed by the capture's own size, as the window's are.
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

/// How a finished frame is presented apart from its window: its pass, size and format, and whether its view's helpers
/// are drawn over it.
struct FinishedFrameOptions {
  label: &'static str,
  size: (u32, u32),
  format: wgpu::TextureFormat,
  is_helped: bool,
}

/// A finished frame presented apart: the texture it was presented into, to copy, and what its view's frame left.
struct FinishedFrame {
  texture: GraphTexture,
  output: SceneOutput,
}
