use xrf_archive::{ArchiveFileDescriptor, ArchiveSharedPayload};
use xrf_collections::HashMap;

/// Index of a project's shared payloads by entry name.
pub(crate) struct ArchiveSharedPayloadIndex<'a> {
  by_name: HashMap<&'a str, &'a ArchiveSharedPayload>,
}

impl<'a> ArchiveSharedPayloadIndex<'a> {
  pub(crate) fn new(payloads: &'a [ArchiveSharedPayload]) -> Self {
    Self {
      by_name: payloads
        .iter()
        .flat_map(|payload| payload.names.iter().map(move |name| (name.as_ref(), payload)))
        .collect(),
    }
  }

  /// Returns the payload `entry` shares with other entries, if any.
  pub(crate) fn get(&self, entry: &ArchiveFileDescriptor) -> Option<&'a ArchiveSharedPayload> {
    self.by_name.get(entry.name.as_ref()).copied()
  }

  /// Returns the other entries located at the same bytes as `entry`, in name order.
  pub(crate) fn list_others_of(&self, entry: &ArchiveFileDescriptor) -> Vec<String> {
    self
      .get(entry)
      .map(|payload| payload.get_others_of(&entry.name).map(ToString::to_string).collect())
      .unwrap_or_default()
  }

  /// Returns the clause that ends a verbose entry line when the entry shares its payload, or an empty string.
  pub(crate) fn describe_others_of(&self, entry: &ArchiveFileDescriptor) -> String {
    let others: Vec<String> = self.list_others_of(entry);

    if others.is_empty() {
      String::new()
    } else {
      format!(", same payload as {}", others.join(", "))
    }
  }
}
