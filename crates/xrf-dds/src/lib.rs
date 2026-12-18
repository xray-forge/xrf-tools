#![doc = include_str!("../README.md")]

mod cpp_runtime;
pub(crate) mod encode;
pub(crate) mod file;
pub(crate) mod mip;
pub(crate) mod renderer;

pub use ddsfile::{D3DFormat, DxgiFormat};
pub use image::{GrayImage, Rgba, RgbaImage};
pub use image_dds::{ImageFormat, Quality};

pub use crate::encode::{DdsEncodeAttempt, DdsEncodeCandidate, DdsEncoding, DdsImageDifference};
pub use crate::file::{DdsBasePatch, DdsFile, DdsFormat, DdsMetadata, DdsPng};
pub use crate::mip::{DdsMipChain, DdsMipFilter, DdsMipmaps};
pub use crate::renderer::{DdsFormatSupport, DdsRenderer};
