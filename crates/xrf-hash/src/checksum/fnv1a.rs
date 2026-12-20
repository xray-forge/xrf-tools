/// The 64-bit FNV-1a of content: a few instructions a byte, the same on every build and platform, and computed at
/// compile time where a constant names a domain by it. It spreads short names well but resists no crafted collision,
/// so it tells apart what the tools themselves name, never content a cache trusts ([`crate::ContentKey`]).
pub struct Fnv1a;

impl Fnv1a {
  /// FNV-1a's 64-bit offset basis.
  const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;

  /// FNV-1a's 64-bit prime.
  const PRIME: u64 = 0x0000_0100_0000_01b3;

  /// The FNV-1a of `bytes`.
  pub const fn of(bytes: &[u8]) -> u64 {
    let mut hash: u64 = Self::OFFSET_BASIS;
    let mut index: usize = 0;

    while index < bytes.len() {
      hash ^= bytes[index] as u64;
      hash = hash.wrapping_mul(Self::PRIME);
      index += 1;
    }

    hash
  }
}

#[cfg(test)]
mod tests {
  use super::Fnv1a;

  #[test]
  fn hashes_content_by_its_fnv1a() {
    // The offset basis for no bytes, and the published value for "a".
    assert_eq!(Fnv1a::of(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(Fnv1a::of(b"a"), 0xaf63_dc4c_8601_ec8c);
  }
}
