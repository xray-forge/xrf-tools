#[cfg(debug_assertions)]
use xrf_renderer_core::{GraphPassReport, GraphReport};

#[cfg(debug_assertions)]
use crate::frame::jitter_guard::jitter_walk::JitterWalk;
#[cfg(debug_assertions)]
use crate::frame::jitter_guard::jittered_read::JitteredRead;

#[cfg(debug_assertions)]
mod jitter_walk;
#[cfg(debug_assertions)]
pub(crate) mod jittered_read;

/// Finds passes that undo a temporal resolve by reading jittered textures after it, which shows as shimmer.
///
/// The view's own targets are tagged `JITTERED`, and the jitter is followed through the passes in order (`JitterWalk`)
/// up to the resolve, tagged `RESOLVES`. A later pass that reads a jittered texture is reported unless it carries that
/// texture's `READS_*` tag, set beside the reason for the read. Every build sets the tags; only builds with debug
/// assertions check them.
#[derive(Default)]
pub(crate) struct JitterGuard {
  /// Reads warned about last; a warning repeats only when they change.
  #[cfg(debug_assertions)]
  warned: Vec<JitteredRead>,
}

impl JitterGuard {
  /// Tag of a texture drawn in a view's own screen space under the frame's jitter.
  pub(crate) const JITTERED: &'static str = "jittered";
  /// Tag of the pass that resolves a view's frame: TAA, DLSS, ray reconstruction or FSR's accumulation.
  pub(crate) const RESOLVES: &'static str = "jitter resolves";
  pub(crate) const READS_ALBEDO: &'static str = "jitter reads albedo";
  pub(crate) const READS_AMBIENT_OCCLUSION: &'static str = "jitter reads ambient occlusion";
  pub(crate) const READS_BLOOM: &'static str = "jitter reads bloom";
  pub(crate) const READS_DEPTH: &'static str = "jitter reads depth";
  pub(crate) const READS_DEPTH_WITH_WATER: &'static str = "jitter reads depth with water";
  pub(crate) const READS_HIGH: &'static str = "jitter reads high";
  pub(crate) const READS_INDIRECT_LIGHT: &'static str = "jitter reads indirect light";
  pub(crate) const READS_RTGI_OUTPUT: &'static str = "jitter reads RTGI output";
  pub(crate) const READS_LIGHT: &'static str = "jitter reads light";
  pub(crate) const READS_MATERIAL: &'static str = "jitter reads material";
  pub(crate) const READS_MOTION: &'static str = "jitter reads motion";
  pub(crate) const READS_NORMAL: &'static str = "jitter reads normal";
  pub(crate) const READS_REFLECTION_HISTORY_FULL: &'static str = "jitter reads reflection history full";
  pub(crate) const READS_REFLECTIONS_ENDS: &'static str = "jitter reads reflections ends";
  pub(crate) const READS_REFLECTIONS_TRACED: &'static str = "jitter reads reflections traced";
  /// Tag for reading the view's scene; all targets that hold it share this label.
  pub(crate) const READS_SCENE: &'static str = "jitter reads scene";

  /// Drawn targets the present pass reads on purpose, for a window or a capture.
  ///
  /// They are the raw targets of the debug views, the scene for the luminance view, the depth or marks copied for a
  /// tool, and the engine's bloom, whose small fixed size averages the jitter away.
  pub(crate) const PRESENT_READS: [&'static str; 14] = [
    Self::READS_ALBEDO,
    Self::READS_AMBIENT_OCCLUSION,
    Self::READS_BLOOM,
    Self::READS_DEPTH,
    Self::READS_INDIRECT_LIGHT,
    Self::READS_RTGI_OUTPUT,
    Self::READS_LIGHT,
    Self::READS_MATERIAL,
    Self::READS_MOTION,
    Self::READS_NORMAL,
    Self::READS_REFLECTION_HISTORY_FULL,
    Self::READS_REFLECTIONS_ENDS,
    Self::READS_REFLECTIONS_TRACED,
    Self::READS_SCENE,
  ];
}

#[cfg(debug_assertions)]
impl JitterGuard {
  /// Prefix of the `READS_*` tags, followed by the texture's label.
  const READS: &'static str = "jitter reads ";

  /// Warns about reads of jittered textures after a resolve that no tag allows, once per change.
  pub(crate) fn watch(&mut self, report: &GraphReport) {
    let reads: Vec<JitteredRead> = Self::list_jittered_reads(report);

    if reads != self.warned {
      if !reads.is_empty() {
        log::warn!("Passes after the temporal resolve read the jittered frame: {reads:?}");
      }

      self.warned = reads;
    }
  }

  /// Returns the sorted, distinct reads of jittered textures after their view's resolve that no tag allows.
  pub(crate) fn list_jittered_reads(report: &GraphReport) -> Vec<JitteredRead> {
    let mut walk: JitterWalk = JitterWalk::of(report);
    let mut reads: Vec<JitteredRead> = Vec::new();

    for pass in &report.passes {
      reads.extend(
        walk
          .step(pass)
          .into_iter()
          .map(|texture| report.textures[texture].label.as_str())
          .filter(|texture| !Self::is_allowed(pass, texture))
          .map(|texture| JitteredRead {
            pass: pass.name.clone(),
            texture: texture.to_string(),
          }),
      );
    }

    reads.sort();
    reads.dedup();
    reads
  }

  /// Returns whether `pass` is tagged as reading `texture` on purpose.
  fn is_allowed(pass: &GraphPassReport, texture: &str) -> bool {
    pass
      .tags
      .iter()
      .any(|tag| tag.strip_prefix(Self::READS) == Some(texture))
  }
}
