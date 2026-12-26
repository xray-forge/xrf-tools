/// Direction of a discrete Fourier transform: from values to frequencies, or back and scaled by the count.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FourierDirection {
  Forward,
  Inverse,
}
