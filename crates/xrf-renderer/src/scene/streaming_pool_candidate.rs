/// Something released that a streaming pool may let go (`StreamingPool::evict`): its key, when it was released, which
/// orders candidates oldest first, and the bytes it holds in each of the `N` pools evicting it.
#[derive(Clone, Debug)]
pub(crate) struct StreamingPoolCandidate<K, T, const N: usize> {
  pub key: K,
  pub released: T,
  pub bytes: [u64; N],
}
