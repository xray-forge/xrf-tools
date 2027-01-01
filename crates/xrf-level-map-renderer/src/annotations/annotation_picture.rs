use std::sync::LazyLock;

use resvg::usvg::FontdbResolver;
use resvg::{tiny_skia, usvg};
use xrf_error::{XrfError, XrfResult};
use xrf_image::{Rgba, RgbaImage};

/// Picture of annotations, to lay over a map.
pub struct AnnotationPicture;

impl AnnotationPicture {
  /// Rasterises `svg` to `width` by `height`, stretching its view box and using system fonts for text. The result has
  /// straight alpha and is transparent where nothing is drawn.
  ///
  /// # Errors
  ///
  /// Returns an error for an SVG that cannot be read, or an empty size.
  pub fn rasterise(svg: &str, (width, height): (u32, u32)) -> XrfResult<RgbaImage> {
    let resolvers: usvg::Resolvers<'_> = usvg::Resolvers {
      font: Self::get_system_fonts(),
      ..usvg::Resolvers::default()
    };
    let tree: usvg::Tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &resolvers)
      .map_err(|error| XrfError::invalid(format!("Failed to read the annotations: {error}")))?;
    let mut pixmap: tiny_skia::Pixmap = tiny_skia::Pixmap::new(width, height)
      .ok_or_else(|| XrfError::invalid(format!("Cannot draw the annotations at {width} by {height} pixels")))?;
    let size: tiny_skia::Size = tree.size();

    resvg::render(
      &tree,
      tiny_skia::Transform::from_scale(width as f32 / size.width(), height as f32 / size.height()),
      &mut pixmap.as_mut(),
    );

    let mut image: RgbaImage = RgbaImage::new(width, height);

    for (pixel, drawn) in image.pixels_mut().zip(pixmap.pixels()) {
      let colour: tiny_skia::ColorU8 = drawn.demultiply();

      *pixel = Rgba([colour.red(), colour.green(), colour.blue(), colour.alpha()]);
    }

    Ok(image)
  }

  /// Returns the system fonts, read once per run because reading takes a few hundred milliseconds.
  fn get_system_fonts() -> &'static FontdbResolver {
    static SYSTEM_FONTS: LazyLock<FontdbResolver> = LazyLock::new(FontdbResolver::system);

    &SYSTEM_FONTS
  }
}
