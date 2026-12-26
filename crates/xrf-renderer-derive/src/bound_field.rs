use proc_macro2::{Ident, TokenStream};
use syn::Type;

/// Field of a parameters struct that takes one binding.
pub(crate) struct BoundField<'a> {
  pub ident: &'a Ident,
  pub ty: &'a Type,
  /// Expression of the binding's index.
  pub index: TokenStream,
  /// String expression of the binding's WGSL name.
  pub name: TokenStream,
}
