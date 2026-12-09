use proc_macro2::{Ident, TokenStream};
use syn::Type;

/// A parameters struct's field taking one binding.
pub(crate) struct BoundField<'a> {
  pub ident: &'a Ident,
  pub ty: &'a Type,
  /// The expression its binding's index is.
  pub index: TokenStream,
  /// The string expression it is named in WGSL.
  pub name: TokenStream,
}
