use xrf_renderer_contract::StaticLayout;
use xrf_renderer_core::Span;

/// Ranges a scene item holds in the static scene's span buffers; `None` where it has no data.
#[derive(Debug, Default)]
pub(crate) struct StaticSpans {
  pub words: [Option<Span>; StaticLayout::COUNT],
  pub indices: Option<Span>,
  /// Clusters and their spheres.
  pub clusters: Option<Span>,
  pub slots: Option<Span>,
  pub places: Option<Span>,
  /// Impostors, with their corners, terms and list entries.
  pub impostors: Option<Span>,
  pub skins: Option<Span>,
  /// Density words of the cut-out traced triangles.
  pub trace_densities: Option<Span>,
}

impl StaticSpans {
  /// Returns the offset of a range, zero for one not held, to which a record's local index is added.
  pub(crate) fn get_offset(span: Option<&Span>) -> u32 {
    span.map_or(0, Span::get_offset)
  }

  /// Returns whether a range holds the buffer's element at `index`.
  pub(crate) fn contains(span: Option<&Span>, index: u32) -> bool {
    span.is_some_and(|span| (span.get_offset()..span.get_offset() + span.get_count()).contains(&index))
  }
}
