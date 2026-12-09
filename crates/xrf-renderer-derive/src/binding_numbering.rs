use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::{Error, Type};

/// How a parameters struct numbers its bindings. A field takes the index one past the field before, unless
/// `#[binding(N)]` numbers it; an included struct takes its run from one past every index before it. Past an included
/// struct the indices are expressions that only the compiler counts, so no field there is numbered by hand.
pub(crate) struct BindingNumbering {
  taken: Vec<u32>,
  next: u32,
  /// The index of the uniform taken last, of those numbered here.
  uniform: Option<u32>,
  after: Option<TokenStream>,
}

impl BindingNumbering {
  /// Numbering from zero, as a pass's parameters number theirs.
  pub(crate) fn new() -> Self {
    Self {
      taken: Vec::new(),
      next: 0,
      uniform: None,
      after: None,
    }
  }

  /// Numbering on from the expression `first`, as an included struct numbers its bindings.
  pub(crate) fn new_from(first: TokenStream) -> Self {
    Self {
      taken: Vec::new(),
      next: 0,
      uniform: None,
      after: Some(first),
    }
  }

  /// The index of the binding field `ident` declares, as `#[binding(N)]` gives it or after the field before.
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

  /// The index of the uniform field `ident` declares, past every uniform before it: the uniforms' offsets are given in
  /// the fields' order and wgpu reads them in the bindings', so out of order each would take another's.
  pub(crate) fn take_uniform(&mut self, given: Option<u32>, ident: &Ident) -> syn::Result<TokenStream> {
    // Past an included struct every index is past those numbered here.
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

  /// The first index of the run the struct `ty` takes, included one past every index before it.
  pub(crate) fn take_included(&mut self, ty: &Type) -> TokenStream {
    let first: TokenStream = self.after.take().unwrap_or_else(|| {
      let first: u32 = self.taken.iter().max().map_or(0, |max| max + 1);

      quote!(#first)
    });

    self.after = Some(quote!((#first + <#ty as ::xrf_renderer_core::IncludedParameters>::COUNT)));

    first
  }
}
