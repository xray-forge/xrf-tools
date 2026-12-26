use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::{Error, Type};

/// Binding indices of a parameters struct, given out field by field.
///
/// A field takes the index after the previous one unless `#[binding(N)]` sets it. An included struct starts after the
/// highest index before it. Only the compiler can count an included struct's bindings, so later indices are expressions
/// and no field after it can be numbered by hand.
pub(crate) struct BindingNumbering {
  taken: Vec<u32>,
  next: u32,
  /// Index of the last uniform numbered here.
  uniform: Option<u32>,
  after: Option<TokenStream>,
}

impl BindingNumbering {
  /// Creates the numbering of a pass's parameters, from zero.
  pub(crate) fn new() -> Self {
    Self {
      taken: Vec::new(),
      next: 0,
      uniform: None,
      after: None,
    }
  }

  /// Creates the numbering of an included struct, from the expression `first`.
  pub(crate) fn new_from(first: TokenStream) -> Self {
    Self {
      taken: Vec::new(),
      next: 0,
      uniform: None,
      after: Some(first),
    }
  }

  /// Returns the index of the field `ident`: `given`, from `#[binding(N)]`, or the one after the previous field's.
  pub(crate) fn take(&mut self, given: Option<u32>, ident: &Ident) -> syn::Result<TokenStream> {
    if let Some(after) = self.after.take() {
      if given.is_some() {
        return Err(Error::new_spanned(
          ident,
          "a binding after an included struct, or in one, takes the index after the binding before",
        ));
      }

      self.after = Some(quote!((#after + 1)));

      return Ok(after);
    }

    let index: u32 = given.unwrap_or(self.next);

    if self.taken.contains(&index) {
      return Err(Error::new_spanned(
        ident,
        format!("binding {index} is already taken by a field before"),
      ));
    }

    self.next = index
      .checked_add(1)
      .ok_or_else(|| Error::new_spanned(ident, format!("binding {index} leaves no index for a binding after it")))?;
    self.taken.push(index);

    Ok(quote!(#index))
  }

  /// Returns the index of the uniform field `ident`, which must be higher than every earlier uniform's.
  ///
  /// Dynamic offsets are passed in field order and wgpu applies them in binding order, so uniforms out of order would
  /// swap offsets.
  pub(crate) fn take_uniform(&mut self, given: Option<u32>, ident: &Ident) -> syn::Result<TokenStream> {
    // After an included struct, every index is higher than those numbered here.
    let is_numbered: bool = self.after.is_none();
    let index: TokenStream = self.take(given, ident)?;

    if is_numbered {
      let place: Option<u32> = self.taken.last().copied();

      if self.uniform > place {
        return Err(Error::new_spanned(
          ident,
          "a uniform is numbered past every uniform before it, the order their offsets are given in",
        ));
      }

      self.uniform = place;
    }

    Ok(index)
  }

  /// Returns the first index of the included struct `ty`, one after the highest index before it.
  pub(crate) fn take_included(&mut self, ty: &Type) -> TokenStream {
    let first: TokenStream = self.after.take().unwrap_or_else(|| {
      let first: u32 = self.taken.iter().max().map_or(0, |max| max + 1);

      quote!(#first)
    });

    self.after = Some(quote!((#first + <#ty as ::xrf_renderer_core::IncludedParameters>::COUNT)));

    first
  }
}
