use xrf_collections::HashMap;
use xrf_error::XrfResult;

use crate::pack::source::{ArchivePackEntry, ArchivePackPayloads};
use crate::pack::volume::{ArchiveAlias, ArchiveAliasCandidate};

/// Payloads already written to the current volume, so an identical file costs a descriptor row and nothing else.
pub(crate) struct ArchiveAliasTable<'e, L> {
  /// Keyed by size and checksum, which several distinct payloads may share, so each key keeps every candidate.
  candidates: HashMap<(u64, u32), Vec<ArchiveAliasCandidate<'e, L>>>,
}

impl<'e, L: Copy> ArchiveAliasTable<'e, L> {
  pub(crate) fn new() -> Self {
    Self {
      candidates: HashMap::default(),
    }
  }

  /// Find an identical payload already in this volume, confirming the match byte for byte.
  pub(crate) fn find(
    &self,
    payloads: &ArchivePackPayloads<'_>,
    contents: &[u8],
    crc: u32,
  ) -> XrfResult<Option<ArchiveAliasCandidate<'e, L>>> {
    let Some(candidates) = self.candidates.get(&(contents.len() as u64, crc)) else {
      return Ok(None);
    };

    for candidate in candidates {
      if payloads.read(candidate.source)? == contents {
        return Ok(Some(*candidate));
      }
    }

    Ok(None)
  }

  /// Record a payload just written for `source`, so a later identical file can point at it.
  pub(crate) fn record(&mut self, source: &'e ArchivePackEntry, size_real: u64, crc: u32, alias: ArchiveAlias<L>) {
    self
      .candidates
      .entry((size_real, crc))
      .or_default()
      .push(ArchiveAliasCandidate { source, alias });
  }

  /// Forget everything, because the volume the locations were in is closed.
  pub(crate) fn reset(&mut self) {
    self.candidates.clear();
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use xrf_testing::GeneratedResources;

  use super::{ArchiveAlias, ArchiveAliasTable};
  use crate::pack::source::{ArchivePackEntry, ArchivePackPayloads};

  const FIRST: &[u8] = b"the first payload";
  const SECOND: &[u8] = b"a different one!!";

  fn write(scope: &str, name: &str, contents: &[u8]) -> ArchivePackEntry {
    let path: PathBuf = GeneratedResources::path(&format!("{scope}/{name}"));

    xrf_fs::create_dir_all(path.parent().expect("scope directory")).expect("scope directory");
    xrf_fs::write(&path, contents).expect("candidate file");

    ArchivePackEntry::of_host(name, path)
  }

  fn alias(location: u32) -> ArchiveAlias<u32> {
    ArchiveAlias {
      location,
      size_compressed: 17,
    }
  }

  /// The alias a lookup found, with the match itself proven by the name it points back to.
  fn find(table: &ArchiveAliasTable<'_, u32>, contents: &[u8], crc: u32, source: &str) -> Option<ArchiveAlias<u32>> {
    table
      .find(&ArchivePackPayloads::Host, contents, crc)
      .expect("lookup")
      .map(|candidate| {
        assert_eq!(
          candidate.source.name, source,
          "the match names the entry whose payload it reuses"
        );

        candidate.alias
      })
  }

  #[test]
  fn an_identical_payload_points_at_the_copy_already_written() {
    let scope: &str = "an_identical_payload_points_at_the_copy_already_written";
    let first: ArchivePackEntry = write(scope, "first.bin", FIRST);
    let mut table: ArchiveAliasTable<'_, u32> = ArchiveAliasTable::new();

    table.record(&first, 17, 42, alias(64));

    assert_eq!(find(&table, FIRST, 42, "first.bin"), Some(alias(64)));
    assert_eq!(find(&table, FIRST, 43, "first.bin"), None, "a different checksum");
    assert_eq!(find(&table, &FIRST[1..], 42, "first.bin"), None, "a different size");
  }

  #[test]
  fn a_key_two_payloads_share_is_resolved_by_the_bytes() {
    // The one case where a wrong answer is silent: an entry aliased onto another file's payload reads back as that
    // other file. Both are recorded under one key here, which a real checksum collision would also produce.
    let scope: &str = "a_key_two_payloads_share_is_resolved_by_the_bytes";
    let first: ArchivePackEntry = write(scope, "first.bin", FIRST);
    let second: ArchivePackEntry = write(scope, "second.bin", SECOND);
    let mut table: ArchiveAliasTable<'_, u32> = ArchiveAliasTable::new();

    table.record(&first, 17, 42, alias(64));

    assert_eq!(
      find(&table, SECOND, 42, "first.bin"),
      None,
      "the key matches and the bytes do not, so nothing is shared"
    );

    table.record(&second, 17, 42, alias(128));

    assert_eq!(find(&table, FIRST, 42, "first.bin"), Some(alias(64)));
    assert_eq!(
      find(&table, SECOND, 42, "second.bin"),
      Some(alias(128)),
      "a candidate behind the first is still reachable"
    );
  }

  #[test]
  fn a_new_volume_shares_nothing_with_the_one_before_it() {
    let scope: &str = "a_new_volume_shares_nothing_with_the_one_before_it";
    let first: ArchivePackEntry = write(scope, "first.bin", FIRST);
    let mut table: ArchiveAliasTable<'_, u32> = ArchiveAliasTable::new();

    table.record(&first, 17, 42, alias(64));
    table.reset();

    // A location addresses one volume, so a surviving entry would point into the wrong file.
    assert_eq!(find(&table, FIRST, 42, "first.bin"), None);
  }
}
