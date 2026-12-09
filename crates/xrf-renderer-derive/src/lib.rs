#![doc = include_str!("../README.md")]

mod binding_numbering;
mod bound_field;
mod included_parameters;
mod parameter_binding;
mod parameter_expansion;
mod parameter_field;
mod pass_parameters;
mod setting_schema;
mod shader_permutation;
mod shader_struct;

use proc_macro::TokenStream;
use syn::{DeriveInput, Error, parse_macro_input};

/// Lays a `#[repr(C)]` struct out as WGSL does and asserts, at compile time, that Rust laid it out the same; see the
/// crate's README.
#[proc_macro_derive(ShaderStruct, attributes(shader))]
pub fn shader_struct_derive(input: TokenStream) -> TokenStream {
  let input: DeriveInput = parse_macro_input!(input as DeriveInput);

  shader_struct::expand(&input)
    .unwrap_or_else(Error::into_compile_error)
    .into()
}

/// Declares one bind group of a pass: its layout, its WGSL declarations, its graph accesses and its bindings, a binding
/// per field in order or as `#[binding(N)]` numbers it, and a run per `#[include]` field; see the crate's README.
#[proc_macro_derive(
  PassParameters,
  attributes(
    parameters,
    binding,
    include,
    uniform,
    storage,
    texture,
    storage_texture,
    sampler,
    acceleration_structure
  )
)]
pub fn pass_parameters_derive(input: TokenStream) -> TokenStream {
  let input: DeriveInput = parse_macro_input!(input as DeriveInput);

  pass_parameters::expand(&input)
    .unwrap_or_else(Error::into_compile_error)
    .into()
}

/// Declares a run of bindings that passes' parameters take in together as one `#[include]` field, numbered on from that
/// field's first and named under it in WGSL; see the crate's README.
#[proc_macro_derive(
  IncludedParameters,
  attributes(
    binding,
    include,
    uniform,
    storage,
    texture,
    storage_texture,
    sampler,
    acceleration_structure
  )
)]
pub fn included_parameters_derive(input: TokenStream) -> TokenStream {
  let input: DeriveInput = parse_macro_input!(input as DeriveInput);

  included_parameters::expand(&input)
    .unwrap_or_else(Error::into_compile_error)
    .into()
}

/// Describes one of the renderer contract's settings for the page: a struct's fields by name, each a number between
/// the bounds its `#[setting(..)]` gives, a list of them, or what its type describes; a unit enum a choice of its
/// variants as they serialize. It expands to `xrf-renderer`'s own `crate::contract::settings::schema` and is derived
/// there alone; see the crate's README.
#[proc_macro_derive(RenderSettingSchema, attributes(setting))]
pub fn setting_schema_derive(input: TokenStream) -> TokenStream {
  let input: DeriveInput = parse_macro_input!(input as DeriveInput);

  setting_schema::expand(&input)
    .unwrap_or_else(Error::into_compile_error)
    .into()
}

/// Declares a shader's permutation domain: each field a WGSL `override` constant of its name in upper case, set from
/// the field's value when a pipeline is made; see the crate's README.
#[proc_macro_derive(ShaderPermutation)]
pub fn shader_permutation_derive(input: TokenStream) -> TokenStream {
  let input: DeriveInput = parse_macro_input!(input as DeriveInput);

  shader_permutation::expand(&input)
    .unwrap_or_else(Error::into_compile_error)
    .into()
}
