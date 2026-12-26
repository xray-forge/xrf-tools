/// Blend factor as a shader script writes it, such as `blend.srcalpha`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum XrayShaderBlendFactor {
  Zero,
  One,
  SourceColor,
  InverseSourceColor,
  SourceAlpha,
  InverseSourceAlpha,
  DestinationAlpha,
  InverseDestinationAlpha,
  DestinationColor,
  InverseDestinationColor,
  SourceAlphaSaturated,
}

impl XrayShaderBlendFactor {
  /// Prefix of every factor, which the script reads from a table called `blend`.
  const PREFIX: &'static str = "blend.";

  /// Returns the factor of a script's name, or `None` for an unknown one.
  pub fn of(name: &str) -> Option<Self> {
    match name.trim().trim_start_matches(Self::PREFIX) {
      "zero" => Some(Self::Zero),
      "one" => Some(Self::One),
      "srccolor" => Some(Self::SourceColor),
      "invsrccolor" => Some(Self::InverseSourceColor),
      "srcalpha" => Some(Self::SourceAlpha),
      "invsrcalpha" => Some(Self::InverseSourceAlpha),
      "destalpha" => Some(Self::DestinationAlpha),
      "invdestalpha" => Some(Self::InverseDestinationAlpha),
      "destcolor" => Some(Self::DestinationColor),
      "invdestcolor" => Some(Self::InverseDestinationColor),
      "srcalphasat" => Some(Self::SourceAlphaSaturated),
      _ => None,
    }
  }
}
