//! The `_bump` and `_bump#` pair a bumped surface binds, generated the way the SDK's own converter does.

mod bump_normal_cache;
mod bump_normal_map;
mod bump_vector;
mod generate_bump_format;
mod generate_bump_gloss;
mod generate_bump_options;
mod generate_bump_processor;
mod generate_bump_result;
mod grey_plane;

pub use generate_bump_format::GenerateBumpFormat;
pub use generate_bump_gloss::GenerateBumpGloss;
pub use generate_bump_options::GenerateBumpOptions;
pub use generate_bump_processor::GenerateBumpProcessor;
pub use generate_bump_result::GenerateBumpResult;
