use std::marker::PhantomData;

/// Zone with a name known only at run time, open until dropped; [`scope!`](crate::scope!) takes a literal.
///
/// Each one allocates its source location as it opens, so never open one per record. It is empty without the `tracy`
/// feature or a running client, and is never `Send`, since Tracy ends a zone on the thread it began on.
#[must_use]
pub struct Scope {
  /// Ends the zone when dropped.
  #[cfg(feature = "tracy")]
  _span: Option<tracy_client::Span>,
  /// Keeps the scope on its thread in every build, also where it holds no span.
  _not_send: PhantomData<*const ()>,
}

impl Scope {
  /// Opens a zone named `name` at the caller's file and line, without a function name.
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
