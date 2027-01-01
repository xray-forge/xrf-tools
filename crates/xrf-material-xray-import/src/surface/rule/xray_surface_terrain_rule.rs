use xray_shaders::{ShaderBlender, ShaderBlenderClass};

use crate::descriptor::XrayBumpNaming;
use crate::surface::{XraySurfaceTerrain, XraySurfaceTerrainLayer};

/// Terrain layers of the blender classes that the deferred renderers draw as terrain.
pub(crate) struct XraySurfaceTerrainRule;

impl XraySurfaceTerrainRule {
  /// Marker before the detail properties that `CBlender_BmmD::Save` writes; the four layers follow its own detail.
  const MARKER: &'static str = "Detail map";

  /// Properties naming the details weighted by the mask's red, green, blue and alpha.
  const LAYERS: [&'static str; 4] = ["R2-R", "R2-G", "R2-B", "R2-A"];

  /// Returns the terrain layers of a blender on a base texture.
  ///
  /// Returns `None` without a base texture, for a class not compiled as `CBlender_BmmD` (`B_LmBmmD` and `B_BmmD` are,
  /// `r2_blenders.cpp`), or when one of the four details is missing, as in blenders before version 3.
  pub(crate) fn describe(blender: &ShaderBlender, base: Option<&str>) -> Option<XraySurfaceTerrain> {
    if !matches!(
      blender.class,
      ShaderBlenderClass::LM_BMM_D | ShaderBlenderClass::BMM_D_OLD
    ) {
      return None;
    }

    let base: &str = base.filter(|it| !it.is_empty())?;
    let mut layers = Self::LAYERS.iter().map(|property| {
      blender
        .texture(Self::MARKER, property)
        .filter(|reference| !reference.is_empty() && *reference != ShaderBlender::NULL_TEXTURE)
        .map(|reference| XraySurfaceTerrainLayer {
          reference: reference.to_owned(),
          bump: XrayBumpNaming::bump_of(reference),
        })
    });
    let layers: [XraySurfaceTerrainLayer; 4] = [layers.next()??, layers.next()??, layers.next()??, layers.next()??];

    Some(XraySurfaceTerrain {
      mask: format!("{base}_mask"),
      layers,
    })
  }
}
