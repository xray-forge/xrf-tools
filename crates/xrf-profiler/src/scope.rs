use std::marker::PhantomData;

/// A zone whose name is known only at run time, open until dropped, where [`scope!`](crate::scope) takes a literal.
///
/// Each one allocates its source location as it opens, so keep it as coarse as a scope, never one per record. It is
/// empty without the `tracy` feature or a running client, and stays on the thread that opened it either way, as Tracy
/// ends a zone on the thread it began on.
#[must_use]
pub struct Scope {
  /// Ends the zone when dropped.
  #[cfg(feature = "tracy")]
  _span: Option<tracy_client::Span>,
  /// Keeps the value on its thread in every build, not only in those whose span does.
  _not_send: PhantomData<*const ()>,
}

impl Scope {
  /// Opens a zone named `name` at the caller's file and line, with no function name, which a caller's location does
  /// not carry.
  #[inline]
  #[track_caller]
  pub fn enter(name: &str) -> Self {
    #[cfg(feature = "tracy")]
    {
      let caller: &std::panic::Location<'_> = std::panic::Location::caller();

      Self {
        _span: tracy_client::Client::running()
          .map(|client| client.span_alloc(Some(name), "", caller.file(), caller.line(), 0)),
        _not_send: PhantomData,
      }
    }

    #[cfg(not(feature = "tracy"))]
    {
      let _ = name;

      Self { _not_send: PhantomData }
    }
  }
}
