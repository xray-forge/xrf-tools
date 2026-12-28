use xrf_bytes::LittleEndian;
use xrf_error::{XrfError, XrfResult};

/// Reader of the lists of a saved mesh, each a run of little-endian 32-bit words.
pub(crate) struct StateReader<'a> {
  rest: &'a [u8],
}

impl<'a> StateReader<'a> {
  /// Bytes of a word.
  const WORD: usize = size_of::<u32>();

  /// Creates a reader at the start of `bytes`.
  pub(crate) fn new(bytes: &'a [u8]) -> Self {
    Self { rest: bytes }
  }

  /// Reads one record of `N` words.
  ///
  /// # Errors
  ///
  /// Returns an error when fewer bytes are left.
  pub(crate) fn read_record<const N: usize>(&mut self) -> XrfResult<[u32; N]> {
    Ok(Self::decode(self.take(1, N * Self::WORD)?))
  }

  /// Reads `count` records of `N` words, each made into an entry by `create`.
  ///
  /// # Errors
  ///
  /// Returns an error when fewer bytes are left, before room for the entries is made.
  pub(crate) fn read_records<const N: usize, T>(
    &mut self,
    count: u32,
    create: impl Fn([u32; N]) -> T,
  ) -> XrfResult<Vec<T>> {
    let records: &[u8] = self.take(count, N * Self::WORD)?;

    Ok(
      records
        .chunks_exact(N * Self::WORD)
        .map(|record| create(Self::decode(record)))
        .collect(),
    )
  }

  /// Reads the bytes left as records of `N` bytes.
  ///
  /// # Errors
  ///
  /// Returns an error when they are not exactly `count` records.
  pub(crate) fn read_last_bytes<const N: usize>(mut self, count: u32) -> XrfResult<Vec<[u8; N]>> {
    let records: Vec<[u8; N]> = self.take(count, N)?.as_chunks::<N>().0.to_vec();

    XrfError::ensure(self.rest.is_empty(), "A saved navigation mesh runs on past its end")?;

    Ok(records)
  }

  /// Takes `count` records of `size` bytes.
  fn take(&mut self, count: u32, size: usize) -> XrfResult<&'a [u8]> {
    let (records, rest): (&[u8], &[u8]) = (count as usize)
      .checked_mul(size)
      .and_then(|size| self.rest.split_at_checked(size))
      .ok_or_else(|| XrfError::invalid("A saved navigation mesh ends early"))?;

    self.rest = rest;

    Ok(records)
  }

  fn decode<const N: usize>(record: &[u8]) -> [u32; N] {
    std::array::from_fn(|word| LittleEndian::read_u32(&record[word * Self::WORD..]))
  }
}
