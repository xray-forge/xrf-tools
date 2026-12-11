#![doc = include_str!("../README.md")]

mod compare;
mod compile;
mod decompile;
mod form;
mod record;
mod rule;
mod tree;

#[cfg(test)]
mod tests;

pub use crate::compare::{GamedataCompareOptions, GamedataComparer, GamedataComparison, GamedataDifference};
pub use crate::compile::{GamedataCompileOptions, GamedataCompileResult, GamedataCompiler};
pub use crate::decompile::{GamedataDecompileOptions, GamedataDecompileResult, GamedataDecompiler};
pub use crate::record::{
  BuildFile, BuildRecord, BuildUnit, FileDigest, RawdataFile, RawdataRecord, RawdataSeed, RecordPath,
};
pub use crate::rule::{AssetExclusion, AssetRefusal, AssetRule};
pub use crate::tree::AssetTally;
