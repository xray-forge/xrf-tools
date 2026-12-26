use serde::{Deserialize, Serialize};

use crate::contract::level::world_surface_span::WorldSurfaceSpan;

/// Geometry drawn by one shader table entry across the resident sectors of a viewport's level.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldSurfaceGeometry {
  pub shader_id: u16,
  /// Drawables of the level's visuals that use the entry.
  pub drawables: u32,
  /// Triangles drawn at full detail, counting a mesh once per place it stands in.
  pub triangles: u32,
  /// Range of the base texture coordinate over all draws together.
  pub span: Option<WorldSurfaceSpan>,
  /// Narrowest range covered by a single draw.
  pub narrowest: Option<WorldSurfaceSpan>,
}

impl WorldSurfaceGeometry {
  pub fn new(shader_id: u16) -> Self {
    Self {
      shader_id,
      drawables: 0,
      triangles: 0,
      span: None,
      narrowest: None,
    }
  }

  /// Adds one draw: its drawables, triangles and texture coordinate range.
  pub fn add(&mut self, drawables: u32, triangles: u32, drawn: Option<WorldSurfaceSpan>) {
    self.merge(&Self {
      shader_id: self.shader_id,
      drawables,
      triangles,
      span: drawn,
      narrowest: drawn,
    });
  }

  /// Adds the counts of another measure of the same entry.
  pub fn merge(&mut self, other: &Self) {
    self.drawables = self.drawables.saturating_add(other.drawables);
    self.triangles = self.triangles.saturating_add(other.triangles);
    self.span = Self::combine_spans(self.span, other.span, WorldSurfaceSpan::merge);
    self.narrowest = Self::combine_spans(self.narrowest, other.narrowest, |held, drawn| {
      if drawn.get_area() < held.get_area() {
        drawn
      } else {
        held
      }
    });
  }

  /// Combines two spans when both exist, else returns the one that does.
  fn combine_spans(
    held: Option<WorldSurfaceSpan>,
    drawn: Option<WorldSurfaceSpan>,
    combine: impl Fn(WorldSurfaceSpan, WorldSurfaceSpan) -> WorldSurfaceSpan,
  ) -> Option<WorldSurfaceSpan> {
    match (held, drawn) {
      (Some(held), Some(drawn)) => Some(combine(held, drawn)),
      (held, drawn) => held.or(drawn),
    }
  }
}
