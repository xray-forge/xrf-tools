use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::{Attribute, Error, LitInt, Meta};

/// Binding of one field, read from its attribute.
pub(crate) enum ParameterBinding {
  Uniform,
  Storage,
  Texture {
    dimension: Dimension,
    sample: Sample,
  },
  StorageTexture {
    dimension: Dimension,
    format: StorageFormat,
    access: Access,
  },
  Sampler {
    kind: SamplerKind,
  },
  AccelerationStructure,
}

#[derive(Clone, Copy)]
pub(crate) enum Dimension {
  D2,
  D2Array,
  Cube,
  CubeArray,
  D3,
}

#[derive(Clone, Copy)]
pub(crate) enum Sample {
  Float,
  Unfilterable,
  Uint,
  Sint,
  Depth,
}

#[derive(Clone, Copy)]
pub(crate) enum Access {
  Read,
  Write,
  ReadWrite,
}

#[derive(Clone, Copy)]
pub(crate) enum SamplerKind {
  Filtering,
  NonFiltering,
  Comparison,
}

/// Format of a storage texture: its `wgpu::TextureFormat` variant and its WGSL texel format.
pub(crate) struct StorageFormat {
  pub variant: Ident,
  pub wgsl: &'static str,
}

/// Words for a texture's dimension.
const DIMENSIONS: &[&str] = &["d2", "d2_array", "cube", "cube_array", "d3"];
/// Words for a sampled texture's sample type.
const SAMPLES: &[&str] = &["float", "unfilterable", "uint", "sint", "depth"];
/// Words for a storage texture's access.
const ACCESSES: &[&str] = &["read", "write", "read_write"];
/// Words for a sampler's kind.
const SAMPLER_KINDS: &[&str] = &["filtering", "non_filtering", "comparison"];

/// Storage texture formats a parameter may use: the attribute's word, the wgpu variant and the WGSL texel format.
const STORAGE_FORMATS: &[(&str, &str, &str)] = &[
  ("rgba8unorm", "Rgba8Unorm", "rgba8unorm"),
  ("rgba16float", "Rgba16Float", "rgba16float"),
  ("rgba32float", "Rgba32Float", "rgba32float"),
  ("rg32float", "Rg32Float", "rg32float"),
  ("r32float", "R32Float", "r32float"),
  ("r32uint", "R32Uint", "r32uint"),
  ("r32sint", "R32Sint", "r32sint"),
  ("rgba32uint", "Rgba32Uint", "rgba32uint"),
];

impl Dimension {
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

impl Sample {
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

impl Access {
  /// Returns the access word of a WGSL storage texture type.
  pub(crate) fn get_wgsl_name(self) -> &'static str {
    match self {
      Self::Read => "read",
      Self::Write => "write",
      Self::ReadWrite => "read_write",
    }
  }
}

impl ParameterBinding {
  /// Parses the binding `attr` declares, or returns `None` when it is not a binding attribute.
  pub(crate) fn parse(attr: &Attribute) -> syn::Result<Option<Self>> {
    let path = attr.path();

    Ok(if path.is_ident("uniform") {
      require_bare(attr)?;
      Some(Self::Uniform)
    } else if path.is_ident("storage") {
      require_bare(attr)?;
      Some(Self::Storage)
    } else if path.is_ident("texture") {
      let words: Vec<String> = read_words(attr)?;

      check_words(attr, &words, &[DIMENSIONS, SAMPLES])?;

      Some(Self::Texture {
        dimension: read_dimension(attr, &words)?,
        sample: read_sample(attr, &words)?,
      })
    } else if path.is_ident("storage_texture") {
      let words: Vec<String> = read_words(attr)?;
      let formats: Vec<&str> = STORAGE_FORMATS.iter().map(|(spelling, _, _)| *spelling).collect();

      check_words(attr, &words, &[DIMENSIONS, &formats, ACCESSES])?;

      let format = words
        .iter()
        .find_map(|word| STORAGE_FORMATS.iter().find(|(spelling, _, _)| spelling == word))
        .ok_or_else(|| Error::new_spanned(attr, "a storage texture names its format, as `rgba16float`"))?;

      Some(Self::StorageTexture {
        dimension: read_dimension(attr, &words)?,
        format: StorageFormat {
          variant: Ident::new(format.1, proc_macro2::Span::call_site()),
          wgsl: format.2,
        },
        access: match () {
          _ if words.iter().any(|word| word == "read_write") => Access::ReadWrite,
          _ if words.iter().any(|word| word == "write") => Access::Write,
          _ if words.iter().any(|word| word == "read") => Access::Read,
          _ => {
            return Err(Error::new_spanned(
              attr,
              "a storage texture is `read`, `write` or `read_write`",
            ));
          }
        },
      })
    } else if path.is_ident("acceleration_structure") {
      require_bare(attr)?;
      Some(Self::AccelerationStructure)
    } else if path.is_ident("sampler") {
      let words: Vec<String> = read_words(attr)?;

      check_words(attr, &words, &[SAMPLER_KINDS])?;

      Some(Self::Sampler {
        kind: match words.first().map(String::as_str) {
          Some("filtering") => SamplerKind::Filtering,
          Some("non_filtering") => SamplerKind::NonFiltering,
          Some("comparison") => SamplerKind::Comparison,
          _ => {
            return Err(Error::new_spanned(
              attr,
              "a sampler is `filtering`, `non_filtering` or `comparison`",
            ));
          }
        },
      })
    } else {
      None
    })
  }
}

/// Reads the index of a field's `#[binding(N)]`, if it has one.
pub(crate) fn read_index(attrs: &[Attribute]) -> syn::Result<Option<u32>> {
  let mut index: Option<u32> = None;

  for attr in attrs.iter().filter(|attr| attr.path().is_ident("binding")) {
    if index.is_some() {
      return Err(Error::new_spanned(attr, "a field is numbered once"));
    }

    index = Some(attr.parse_args::<LitInt>()?.base10_parse()?);
  }

  Ok(index)
}

/// Reads the words inside an attribute's parentheses, such as `d2, float`.
fn read_words(attr: &Attribute) -> syn::Result<Vec<String>> {
  let mut words: Vec<String> = Vec::new();

  if let Meta::List(_) = &attr.meta {
    attr.parse_nested_meta(|meta| {
      words.push(
        meta
          .path
          .get_ident()
          .map(Ident::to_string)
          .ok_or_else(|| meta.error("expected a word"))?,
      );
      Ok(())
    })?;
  }

  Ok(words)
}

/// Refuses arguments to a binding kind that takes none, which would otherwise be ignored.
pub(crate) fn require_bare(attr: &Attribute) -> syn::Result<()> {
  match &attr.meta {
    Meta::Path(_) => Ok(()),
    _ => Err(Error::new_spanned(attr, "this binding kind takes no arguments")),
  }
}

/// Refuses a word that is in none of `groups`, and a second word of the same group.
fn check_words(attr: &Attribute, words: &[String], groups: &[&[&str]]) -> syn::Result<()> {
  let mut seen: Vec<usize> = Vec::new();

  for word in words {
    let group: usize = groups
      .iter()
      .position(|group| group.contains(&word.as_str()))
      .ok_or_else(|| Error::new_spanned(attr, format!("`{word}` is not a word this binding takes")))?;

    if seen.contains(&group) {
      return Err(Error::new_spanned(
        attr,
        format!("`{word}` repeats or contradicts a word before it"),
      ));
    }

    seen.push(group);
  }

  Ok(())
}

fn read_dimension(attr: &Attribute, words: &[String]) -> syn::Result<Dimension> {
  words
    .iter()
    .find_map(|word| match word.as_str() {
      "d2" => Some(Dimension::D2),
      "d2_array" => Some(Dimension::D2Array),
      "cube" => Some(Dimension::Cube),
      "cube_array" => Some(Dimension::CubeArray),
      "d3" => Some(Dimension::D3),
      _ => None,
    })
    .ok_or_else(|| {
      Error::new_spanned(
        attr,
        "a texture names its dimension: `d2`, `d2_array`, `cube`, `cube_array` or `d3`",
      )
    })
}

fn read_sample(attr: &Attribute, words: &[String]) -> syn::Result<Sample> {
  words
    .iter()
    .find_map(|word| match word.as_str() {
      "float" => Some(Sample::Float),
      "unfilterable" => Some(Sample::Unfilterable),
      "uint" => Some(Sample::Uint),
      "sint" => Some(Sample::Sint),
      "depth" => Some(Sample::Depth),
      _ => None,
    })
    .ok_or_else(|| {
      Error::new_spanned(
        attr,
        "a texture names what it samples: `float`, `unfilterable`, `uint`, `sint` or `depth`",
      )
    })
}
