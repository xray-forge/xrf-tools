use crate::tracer::bvh::bvh_tracer::BvhTracer;
use crate::tracer::bvh::bvh8_child::Bvh8Child;

/// A child a packet is still to be walked through, for the packet's rays its mask names.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BvhPacketVisit {
  pub(crate) child: Bvh8Child,
  /// The packet's rays reaching the child's box, a bit each.
  pub(crate) mask: [u64; BvhTracer::MASK_WORDS],
}

impl BvhPacketVisit {
  /// The rays the mask names, by their place in the packet.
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
