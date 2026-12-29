use xray_spawn::{AlifeObject, AlifeObjectInherited};
use xrf_game_definition::{DefinitionChoice, DefinitionWriter};
use xrf_game_lighting::LightType;
use xrf_ltx::Section;
use xrf_math::glam::Vec3;
use xrf_visual::{LightKind, ObjectLight};

use crate::import::config_vector::ConfigVector;
use crate::import::definition_import_note::DefinitionImportNote;

/// Import of the light of a spawn's hanging lamp.
pub(crate) struct LightImport;

impl LightImport {
  /// Widest cone that the game draws, in degrees.
  const MOST_CONE: f32 = 120.0;

  /// Writes the light that `object` of `section`, placed as `header`, gives with the R2 renderer, if any. One that the
  /// game could not draw is noted and left out, and an ambient light that reaches nowhere is left out. Without a
  /// visual, as `has_visual` tells, there is no bone to hang on, so a bone's name is left out too.
  pub(crate) fn write(
    placement: &mut DefinitionWriter,
    header: &str,
    object: &AlifeObject,
    section: &Section,
    has_visual: bool,
    notes: &mut Vec<DefinitionImportNote>,
  ) {
    let AlifeObjectInherited::CseAlifeObjectHangingLamp(lamp) = &object.inherited else {
      return;
    };
    let Some(light) = ObjectLight::of_lamp(object, lamp, Some(section)) else {
      return;
    };
    let is_spot: bool = light.kind == LightKind::Spot;

    if light.range <= 0.0 || light.brightness < 0.0 || is_spot && (light.cone <= 0.0 || light.near <= 0.0) {
      notes.push(DefinitionImportNote::of_key(
        header,
        "light",
        "is left out: its lamp has no range, no cone or a brightness below 0",
      ));

      return;
    }

    placement.write("light.type", LightType::from(light.kind).get_name());
    placement.write("light.color", ConfigVector::of(Vec3::from(light.color)));
    placement.write("light.intensity", light.brightness);
    placement.write("light.range", light.range);
    Self::write_bone(placement, "light.bone", &light.bone, has_visual);
    Self::write_name(placement, "light.animation", &light.animation);

    if is_spot {
      placement.write("light.cone_angle", light.cone.to_degrees().min(Self::MOST_CONE));
      placement.write("light.near_plane", light.near);
      Self::write_name(placement, "light.projector", &light.projector);
    }

    placement.write("light.casts_shadows", light.is_shadowed);

    if light.volumetric.is_asked {
      placement.write("light.shafts.quality", light.volumetric.quality);
      placement.write("light.shafts.intensity", light.volumetric.intensity);
      placement.write("light.shafts.distance", light.volumetric.distance);
    }

    if let Some(ambient) = light
      .ambient
      .filter(|ambient| ambient.range > 0.0 && ambient.power > 0.0)
    {
      placement.write("light.ambient.intensity", ambient.power);
      placement.write("light.ambient.range", ambient.range);
      Self::write_bone(placement, "light.ambient.bone", &ambient.bone, has_visual);
      placement.write("light.ambient.casts_shadows", ambient.is_shadowed);
    }
  }

  /// Writes the name of the bone `name` as `field`, when there is a visual with bones.
  fn write_bone(placement: &mut DefinitionWriter, field: &str, name: &str, has_visual: bool) {
    if has_visual {
      Self::write_name(placement, field, name);
    }
  }

  /// Writes `name` as `field`, unless it is empty and so names nothing.
  fn write_name(placement: &mut DefinitionWriter, field: &str, name: &str) {
    if !name.is_empty() {
      placement.write(field, name);
    }
  }
}
