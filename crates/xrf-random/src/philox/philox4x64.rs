/// Philox4x64-10 counter-based generator (Random123, C++26 `std::philox4x64`): a keyed bijection from a 256-bit counter
/// to 256 random bits. It keeps no state, so the same key and counter give the same bits everywhere.
pub(crate) struct Philox4x64;

impl Philox4x64 {
  /// Round count for 64-bit words, as in Random123 and C++26.
  const ROUNDS: usize = 10;

  /// Round multipliers.
  const MULTIPLIERS: [u64; 2] = [0xd2e7_470e_e14c_6c93, 0xca5a_8263_9512_1157];

  /// Per-round key increments: the bits of the golden ratio and `sqrt(3) − 1`.
  const KEY_STEPS: [u64; 2] = [0x9e37_79b9_7f4a_7c15, 0xbb67_ae85_84ca_a73b];

  /// Returns the four random words of `counter` under `key`.
  pub(crate) fn generate(counter: [u64; 4], key: [u64; 2]) -> [u64; 4] {
    let mut words: [u64; 4] = counter;
    let mut key: [u64; 2] = key;

    for round in 0..Self::ROUNDS {
      if round > 0 {
        key = [
          key[0].wrapping_add(Self::KEY_STEPS[0]),
          key[1].wrapping_add(Self::KEY_STEPS[1]),
        ];
      }

      let [high0, low0] = Self::multiply(Self::MULTIPLIERS[0], words[0]);
      let [high1, low1] = Self::multiply(Self::MULTIPLIERS[1], words[2]);

      words = [high1 ^ words[1] ^ key[0], low1, high0 ^ words[3] ^ key[1], low0];
    }

    words
  }

  /// Returns the full product of `a` and `b`, high word first.
  fn multiply(a: u64, b: u64) -> [u64; 2] {
    let product: u128 = u128::from(a) * u128::from(b);

    [(product >> 64) as u64, product as u64]
  }
}
