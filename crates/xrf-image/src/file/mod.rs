//! Reading and writing of image files.

mod image_file_reader;
mod image_shape;
mod png_compression;
mod png_encoder;
mod png_file;
mod tga_file;

pub use image_file_reader::ImageFileReader;
pub use image_shape::ImageShape;
pub use png_compression::PngCompression;
pub use png_encoder::PngEncoder;
pub use png_file::PngFile;
pub use tga_file::TgaFile;
