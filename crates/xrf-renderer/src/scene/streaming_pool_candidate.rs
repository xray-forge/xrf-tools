/// Released resource a streaming pool may evict (`StreamingPool::evict`): its key, its release time, which orders
/// candidates, and the bytes it holds in each of the `N` pools.
#[derive(Clone, Debug)]
pub(crate) struct StreamingPoolCandidate<K, T, const N: usize> {
  pub key: K,
  pub released: T,
  pub bytes: [u64; N],
}
