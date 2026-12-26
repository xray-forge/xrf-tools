use crate::graph::access::{GraphColorAttachment, GraphDepthAttachment, GraphTarget};
use crate::graph::execute::{ComputeContext, EncoderContext, RasterContext};

/// Recording of a raster pass, run inside the render pass the graph opens for it.
pub(crate) type RasterRecord<'a> = Box<dyn for<'c> FnOnce(&mut RasterContext<'c>) + Send + 'a>;

/// Recording of a compute pass, run inside the compute pass the graph opens for it.
pub(crate) type ComputeRecord<'a> = Box<dyn for<'c> FnOnce(&mut ComputeContext<'c>) + Send + 'a>;

/// Recording of an encoder pass, given the encoder itself.
pub(crate) type EncoderRecord<'a> = Box<dyn for<'c> FnOnce(&mut EncoderContext<'c>) + Send + 'a>;

/// Recording of a pass, by kind.
pub(crate) enum GraphPassWork<'a> {
  /// Draws into its attachments; consecutive raster passes into the same attachments share one render pass.
  Raster {
    colors: Vec<GraphColorAttachment>,
    depth: Option<GraphDepthAttachment>,
    record: RasterRecord<'a>,
  },
  Compute {
    record: ComputeRecord<'a>,
  },
  /// Records on the encoder: copies, or, for a bridge, its own render and compute passes.
  Encoder {
    is_bridge: bool,
    record: EncoderRecord<'a>,
  },
}

impl GraphPassWork<'_> {
  pub(crate) fn get_colors(&self) -> &[GraphColorAttachment] {
    match self {
      Self::Raster { colors, .. } => colors,
      _ => &[],
    }
  }

  pub(crate) fn get_depth(&self) -> Option<&GraphDepthAttachment> {
    match self {
      Self::Raster { depth, .. } => depth.as_ref(),
      _ => None,
    }
  }

  /// Lists the attachments, each colour in order and then the depth; empty for a compute or encoder pass.
  pub(crate) fn list_targets(&self) -> impl Iterator<Item = GraphTarget> + '_ {
    self
      .get_colors()
      .iter()
      .map(|color| color.target)
      .chain(self.get_depth().map(|depth| depth.target))
  }

  pub(crate) fn is_raster(&self) -> bool {
    matches!(self, Self::Raster { .. })
  }
}
