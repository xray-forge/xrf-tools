#![doc = include_str!("../README.md")]

mod binding_numbering;
mod bound_field;
mod included_parameters;
mod parameter_binding;
mod parameter_expansion;
mod parameter_field;
mod pass_parameters;
mod shader_permutation;
mod shader_struct;

use proc_macro::TokenStream;
use syn::{DeriveInput, Error, parse_macro_input};

/// Declares a `#[repr(C)]` struct shared by a shader and Rust, and asserts at compile time that both lay it out the
/// same.
///
/// See the crate's README for the attributes.
#[proc_macro_derive(ShaderStruct, attributes(shader))]
pub fn shader_struct_derive(input: TokenStream) -> TokenStream {
  let input: DeriveInput = parse_macro_input!(input as DeriveInput);

  shader_struct::expand(&input)
    .unwrap_or_else(Error::into_compile_error)
    .into()
}

/// Declares one bind group of a pass: its layout, WGSL declarations, graph accesses and bindings.
///
/// Each field is one binding, or a run of them with `#[include]`. See the crate's README for the attributes.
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

/// Declares a run of bindings that passes' parameters share through an `#[include]` field.
///
/// See the crate's README for its numbering and WGSL names.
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

/// Declares a shader's permutations: each field is a WGSL `override` constant named in upper case, set from the field's
/// value when a pipeline is made.
#[proc_macro_derive(ShaderPermutation)]
pub fn shader_permutation_derive(input: TokenStream) -> TokenStream {
  let input: DeriveInput = parse_macro_input!(input as DeriveInput);

  shader_permutation::expand(&input)
    .unwrap_or_else(Error::into_compile_error)
    .into()
}
