use xrf_renderer_contract::RenderViewOptions;

use crate::context::gpu_tracing::GpuTracing;
use crate::feature::lighting::bitmask::bitmask_pass_names::BitmaskPassNames;

/// Results of a frame's visibility-bitmask search: VBAO's occlusion, the indirect light, or both.
///
/// RTAO's occlusion is traced in the search's place, then accumulated and filtered the same way.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct BitmaskSearch {
  /// Whether its visibility is the frame's ambient occlusion.
  pub is_occluding: bool,
  /// Whether it gathers the indirect light.
  pub is_lit: bool,
  /// Whether the occlusion is traced: RTAO is asked for and the GPU traces rays.
  pub is_traced: bool,
}

impl BitmaskSearch {
  /// Name of the pass that copies the frame's light for the search to gather.
  pub(crate) const SOURCE_PASS: &'static str = "indirect source";
  /// Name of the pass that traces the occlusion's rays.
  pub(crate) const TRACE_PASS: &'static str = "rtao";

  /// Creates the search a view asks for on a GPU with the given `tracing`.
  ///
  /// Returns `None` when the view is unlit or wireframe, or asks for neither VBAO, RTAO nor the indirect light.
  pub(crate) fn new(options: &RenderViewOptions, tracing: GpuTracing) -> Option<Self> {
    if !options.mode.is_lit || options.mode.is_wireframe {
      return None;
    }

    let occlusion = &options.features.ambient_occlusion;
    let is_occluding: bool = occlusion.is_enabled && !occlusion.is_gtao();
    let search: Self = Self {
      is_occluding,
      is_lit: options.features.indirect_light.is_drawn(),
      is_traced: is_occluding && occlusion.is_traced() && tracing.is_available(),
    };

    (search.is_occluding || search.is_lit).then_some(search)
  }

  pub(crate) fn get_names(self) -> BitmaskPassNames {
    match (self.is_occluding, self.is_lit, self.is_traced) {
      (true, true, true) => BitmaskPassNames {
        search: "indirect light",
        accumulate: "rtao + indirect accumulate",
        filter: "rtao + indirect filter",
      },
      (true, false, true) => BitmaskPassNames {
        search: "vbao",
        accumulate: "rtao accumulate",
        filter: "rtao filter",
      },
      (true, true, false) => BitmaskPassNames {
        search: "vbao + indirect",
        accumulate: "vbao + indirect accumulate",
        filter: "vbao + indirect filter",
      },
      (false, true, _) => BitmaskPassNames {
        search: "indirect light",
        accumulate: "indirect accumulate",
        filter: "indirect filter",
      },
      _ => BitmaskPassNames {
        search: "vbao",
        accumulate: "vbao accumulate",
        filter: "vbao filter",
      },
    }
  }
}
