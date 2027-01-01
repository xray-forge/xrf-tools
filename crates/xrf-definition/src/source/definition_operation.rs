use xrf_ltx::LtxKeyOperation;

/// Operation of a line on its field. A patch applies its lines in this order, so their own order never matters: a field
/// is cleared before it is set, and a list loses items before it gains any.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum DefinitionOperation {
  /// `!rate`: unset the field, or the part with everything under it.
  Unset,
  /// `fire = { rate = 2 }` in a patch: clear the part for the fields of the record.
  Replace,
  /// `rate = 2`.
  Set,
  /// `<modes = burst`: remove items from the list.
  Remove,
  /// `>modes = burst`: add items to the list.
  Append,
  /// `>changes = { amount = 1 }`: add a record to the list, numbered after its last.
  AppendRecord,
}

impl DefinitionOperation {
  /// Returns what the prefix of a line, `operation`, does to one value.
  pub(crate) fn of(operation: LtxKeyOperation) -> Self {
    match operation {
      LtxKeyOperation::Set => Self::Set,
      LtxKeyOperation::Delete => Self::Unset,
      LtxKeyOperation::ListAppend => Self::Append,
      LtxKeyOperation::ListRemove => Self::Remove,
    }
  }

  /// Returns whether one layer may do both `self` and `other` to one field. A list that is unset takes new records, which
  /// replaces all it had.
  pub(crate) fn goes_with(self, other: Self) -> bool {
    matches!(
      (self, other),
      (Self::Remove, Self::Append)
        | (Self::Append, Self::Remove)
        | (Self::Unset, Self::AppendRecord)
        | (Self::AppendRecord, Self::Unset | Self::AppendRecord)
    )
  }
}
