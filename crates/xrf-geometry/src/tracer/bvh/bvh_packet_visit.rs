use crate::tracer::bvh::bvh_tracer::BvhTracer;
use crate::tracer::bvh::bvh8_child::Bvh8Child;

/// A child still to be walked, for the rays of a packet that its mask names.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BvhPacketVisit {
  pub(crate) child: Bvh8Child,
  /// Rays of the packet that reach the child's box, one bit each.
  pub(crate) mask: [u64; BvhTracer::MASK_WORDS],
}

impl BvhPacketVisit {
  /// Lists the rays of the mask, by their index in the packet.
  pub(crate) fn iter_rays(&self) -> impl Iterator<Item = usize> {
    self.mask.into_iter().enumerate().flat_map(|(word, bits)| {
      std::iter::successors((bits != 0).then_some(bits), |bits| {
        let rest: u64 = bits & (bits - 1);

        (rest != 0).then_some(rest)
      })
      .map(move |bits| word * 64 + bits.trailing_zeros() as usize)
    })
  }
}
