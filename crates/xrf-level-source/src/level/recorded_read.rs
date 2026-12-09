use xrf_vfs::{XrayInputRecord, XraySearch};

/// What one read of a level gave, with the inputs it read it from.
pub(crate) struct RecordedRead<T> {
  pub value: T,
  pub inputs: XrayInputRecord,
}

impl<T> RecordedRead<T> {
  /// Reads through `search`, recording the read's own inputs.
  pub(crate) fn of(search: &XraySearch, read: impl FnOnce(&XraySearch) -> T) -> Self {
    Self::record(XrayInputRecord::new(), search, read)
  }

  /// Reads over what `earlier` gave, whose inputs invalidate this read too.
  pub(crate) fn over<E>(earlier: &RecordedRead<E>, search: &XraySearch, read: impl FnOnce(&XraySearch) -> T) -> Self {
    let inputs: XrayInputRecord = XrayInputRecord::new();

    inputs.extend_from(&earlier.inputs);

    Self::record(inputs, search, read)
  }

  fn record(inputs: XrayInputRecord, search: &XraySearch, read: impl FnOnce(&XraySearch) -> T) -> Self {
    Self {
      value: read(&search.clone().with_recording(&inputs)),
      inputs,
    }
  }
}
