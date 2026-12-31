use xrf_definition::DefinitionEntry;

/// Place of a clip that plays over another.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipLayer {
  /// Bone it plays on, with those below it.
  pub bone: String,
  /// Weight over what is below it.
  pub weight: f32,
}

impl ClipLayer {
  /// Reads the layer that a clip is, whose fields start with `path`, or `None` for one that is none.
  pub(crate) fn read(entry: &DefinitionEntry, path: &str) -> Option<Self> {
    Some(Self {
      bone: String::from(entry.get_text(&format!("{path}layer_bone"))?),
      weight: entry
        .get_text(&format!("{path}layer_weight"))
        .and_then(|it| it.parse().ok())
        .filter(|it: &f32| it.is_finite() && *it >= 0.0)
        .unwrap_or(1.0),
    })
  }
}
