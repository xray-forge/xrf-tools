use xray_editable_object::EditableOccluder;
use xrf_dds::{DdsEncoding, DdsMipChain, DdsMipmaps, ImageFormat, Quality};
use xrf_error::XrfResult;
use xrf_image::{Rgba, RgbaImage};
use xrf_material::{XraySurfaceDeclaration, XraySurfaceDescriptor, XraySurfaceDraw};
use xrf_visual::VisualDescription;

/// Look of an occluder object, which the game never draws: every face in one translucent colour, as
/// `CEditableObject::Render` draws it in the Level Editor.
pub(crate) struct SceneOccluderLook;

impl SceneOccluderLook {
  /// Texture name of a sight occluder's fill, which matches no game texture.
  pub(crate) const HOM_TEXTURE: &'static str = "$editor\\occluder_hom";

  /// Texture name of a sound occluder's fill, which matches no game texture.
  pub(crate) const SOUND_TEXTURE: &'static str = "$editor\\occluder_sound";

  /// Fill colour of a sight occluder in the editor, `0xA0FFFFFF`, as RGBA.
  pub(crate) const HOM_FILL: [u8; 4] = [0xff, 0xff, 0xff, 0xa0];

  /// Fill colour of a sound occluder in the editor, `0xA00000FF`, as RGBA.
  pub(crate) const SOUND_FILL: [u8; 4] = [0x00, 0x00, 0xff, 0xa0];

  /// Edge length of a fill texture, in texels: one block, the minimum of a block-compressed texture.
  const FILL_SIZE: u32 = DdsEncoding::BLOCK_SIZE;

  /// Sets the `occluder`'s fill texture on every submesh of `description` and returns their surfaces, blended without
  /// an alpha test.
  pub(crate) fn dress(occluder: EditableOccluder, description: &mut VisualDescription) -> Vec<XraySurfaceDescriptor> {
    // todo: Draw an occluder's edges over its fill in the editor's edge colour (`0x40B64646` for sight, `0xFF000000`
    // for sound); the renderer has no wire draw for one model alone.
    let texture: String = String::from(Self::get_texture(occluder));
    let fill: XraySurfaceDescriptor = XraySurfaceDescriptor {
      draw: XraySurfaceDraw::Blended { reference: 0 },
      ..XraySurfaceDescriptor::opaque(None, XraySurfaceDeclaration::Undeclared)
    }
    .resolved_from(&texture, std::slice::from_ref(&texture));

    for submesh in &mut description.submeshes {
      submesh.texture_name = Some(texture.clone());
    }

    vec![fill; description.submeshes.len()]
  }

  /// Returns the DDS bytes of the fill texture `reference`, one flat block of colour, or `None` for any other
  /// reference.
  ///
  /// # Errors
  ///
  /// Returns an error when the fill does not encode.
  pub(crate) fn read_texture(reference: &str) -> XrfResult<Option<Vec<u8>>> {
    let fill: [u8; 4] = match reference {
      Self::HOM_TEXTURE => Self::HOM_FILL,
      Self::SOUND_TEXTURE => Self::SOUND_FILL,
      _ => return Ok(None),
    };
    let base: RgbaImage = RgbaImage::from_pixel(Self::FILL_SIZE, Self::FILL_SIZE, Rgba(fill));

    DdsEncoding::new(ImageFormat::BC3RgbaUnorm, Quality::Fast)
      .encode(&DdsMipChain::build(base, DdsMipmaps::Disabled)?)?
      .write_to_bytes()
      .map(Some)
  }

  /// Returns the texture name of an `occluder`'s fill.
  const fn get_texture(occluder: EditableOccluder) -> &'static str {
    match occluder {
      EditableOccluder::Hom => Self::HOM_TEXTURE,
      EditableOccluder::Sound => Self::SOUND_TEXTURE,
    }
  }
}
