/// Result of judging one descriptor's bump declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TextureBumpVerdict {
  /// The descriptor asks for no bump.
  Undeclared,
  /// The engine binds a bump and its companion, each either the declared file or a substitute.
  Bound {
    is_bump_missing: bool,
    is_companion_missing: bool,
  },
  /// The descriptor asks for a bump the engine never reads.
  InvalidDeclaration,
}
