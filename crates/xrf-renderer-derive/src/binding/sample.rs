use proc_macro2::TokenStream;
use quote::quote;
use syn::{Attribute, Error};

use crate::binding::dimension::Dimension;

#[derive(Clone, Copy)]
pub(crate) enum Sample {
  Float,
  Unfilterable,
  Uint,
  Sint,
  Depth,
}

impl Sample {
  /// Words for a sampled texture's sample type.
  pub(super) const WORDS: &[&str] = &["float", "unfilterable", "uint", "sint", "depth"];

  /// Reads the sample type that `words` of `attr` name.
  pub(super) fn read(attr: &Attribute, words: &[String]) -> syn::Result<Self> {
    words
      .iter()
      .find_map(|word| match word.as_str() {
        "float" => Some(Self::Float),
        "unfilterable" => Some(Self::Unfilterable),
        "uint" => Some(Self::Uint),
        "sint" => Some(Self::Sint),
        "depth" => Some(Self::Depth),
        _ => None,
      })
      .ok_or_else(|| {
        Error::new_spanned(
          attr,
          "a texture names what it samples: `float`, `unfilterable`, `uint`, `sint` or `depth`",
        )
      })
  }

  /// Returns the expression of the wgpu sample type.
  pub(crate) fn to_type(self) -> TokenStream {
    let variant: TokenStream = match self {
      Self::Float => quote!(Float { filterable: true }),
      Self::Unfilterable => quote!(Float { filterable: false }),
      Self::Uint => quote!(Uint),
      Self::Sint => quote!(Sint),
      Self::Depth => quote!(Depth),
    };

    quote!(::xrf_renderer_core::wgpu::TextureSampleType::#variant)
  }

  /// Formats the WGSL type of a texture of `dimension` with this sample type.
  pub(crate) fn format_texture(self, dimension: Dimension) -> String {
    let name: &str = dimension.get_wgsl_name();

    match self {
      Self::Depth => format!("texture_depth_{name}"),
      Self::Float | Self::Unfilterable => format!("texture_{name}<f32>"),
      Self::Uint => format!("texture_{name}<u32>"),
      Self::Sint => format!("texture_{name}<i32>"),
    }
  }
}
