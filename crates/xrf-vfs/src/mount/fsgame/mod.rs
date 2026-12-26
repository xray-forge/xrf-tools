//! Layout files: `fsgame.ltx` and its Enhanced Edition namesakes, which declare an installation's directories, and the
//! SDK's `fs.ltx` in the same format, which adds rawdata.

mod fsgame_declaration;
mod fsgame_file;
#[cfg(test)]
mod tests;
mod xray_sdk_installation;

pub use fsgame_declaration::FsgameDeclaration;
pub use fsgame_file::FsgameFile;
pub use xray_sdk_installation::XraySdkInstallation;
