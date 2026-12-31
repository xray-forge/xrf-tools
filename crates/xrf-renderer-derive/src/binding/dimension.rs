use proc_macro2::TokenStream;
use quote::quote;
use syn::{Attribute, Error};

#[derive(Clone, Copy)]
pub(crate) enum Dimension {
  D2,
  D2Array,
  Cube,
  CubeArray,
  D3,
}

impl Dimension {
  /// Words for a texture's dimension.
  pub(super) const WORDS: &[&str] = &["d2", "d2_array", "cube", "cube_array", "d3"];

  /// Reads the dimension that `words` of `attr` name.
  pub(super) fn read(attr: &Attribute, words: &[String]) -> syn::Result<Self> {
    words
      .iter()
      .find_map(|word| match word.as_str() {
        "d2" => Some(Self::D2),
        "d2_array" => Some(Self::D2Array),
        "cube" => Some(Self::Cube),
        "cube_array" => Some(Self::CubeArray),
        "d3" => Some(Self::D3),
        _ => None,
      })
      .ok_or_else(|| {
        Error::new_spanned(
          attr,
          "a texture names its dimension: `d2`, `d2_array`, `cube`, `cube_array` or `d3`",
        )
      })
  }

  /// Returns the expression of the wgpu view dimension.
  pub(crate) fn to_view(self) -> TokenStream {
    let variant: TokenStream = match self {
      Self::D2 => quote!(D2),
      Self::D2Array => quote!(D2Array),
      Self::Cube => quote!(Cube),
      Self::CubeArray => quote!(CubeArray),
      Self::D3 => quote!(D3),
    };

    quote!(::xrf_renderer_core::wgpu::TextureViewDimension::#variant)
  }

  /// Returns the dimension's part of a WGSL texture type name.
  pub(crate) fn get_wgsl_name(self) -> &'static str {
    match self {
      Self::D2 => "2d",
      Self::D2Array => "2d_array",
      Self::Cube => "cube",
      Self::CubeArray => "cube_array",
      Self::D3 => "3d",
    }
  }
}
