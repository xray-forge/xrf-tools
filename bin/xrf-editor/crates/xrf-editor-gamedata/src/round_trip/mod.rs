//! A gamedata's round trip through rawdata, as jobs: a decompile and a compile, each ending with what it wrote or as
//! stopped.

mod gamedata_compile_summary;
mod gamedata_decompile_summary;

#[cfg(test)]
mod tests;

pub use gamedata_compile_summary::GamedataCompileSummary;
pub use gamedata_decompile_summary::GamedataDecompileSummary;
