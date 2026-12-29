use xray_spawn::{AlifeObject, AlifeObjectHangingLamp};
use xrf_ltx::Section;
use xrf_math::Vector3d;

use crate::data::lights::light_kind::LightKind;
use crate::data::lights::light_volumetric::LightVolumetric;
use crate::data::lights::object_ambient_light::ObjectAmbientLight;

/// Light of an object placed in a level, in engine space, before its bone, animation and projector are found.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectLight {
  /// Place of the object, and its turn about the axes in radians, as a spawn holds them.
  pub position: Vector3d,
  pub direction: Vector3d,
  /// Visual of the object, which has the bones.
  pub visual: Option<String>,
  pub kind: LightKind,
  /// Colour in `[0, 1]`, before the brightness.
  pub color: [f32; 3],
  pub brightness: f32,
  pub range: f32,
  /// Bone the light hangs on; empty for the object itself.
  pub bone: String,
  /// Animation that replaces the colour; empty for none.
  pub animation: String,
  /// Full cone angle of a spot, in radians.
  pub cone: f32,
  /// Near plane of a spot's projection.
  pub near: f32,
  /// Projector of a spot; empty for the engine's own.
  pub projector: String,
  pub is_shadowed: bool,
  pub volumetric: LightVolumetric,
  /// Second light, of the same colour.
  pub ambient: Option<ObjectAmbientLight>,
}

impl ObjectLight {
  /// Script binder of a signal rocket (`bind_signal_light.script`), which turns its lamp off until a scripted launch.
  const SIGNAL_LIGHT_BINDING: &'static str = "bind_signal_light.init";

  /// Vanilla section of a signal rocket, used when there are no configs to read a binder from.
  const SIGNAL_LIGHT_SECTION: &'static str = "lights_signal_light";

  /// Reads the light of `object`, a hanging `lamp` of `section` (`CHangingLamp::net_Spawn`), which overrides the lamp's
  /// shadows; `None` without the configs.
  ///
  /// Returns `None` for a lamp the engine does not spawn on R2, a broken one and a signal rocket.
  pub fn of_lamp(object: &AlifeObject, lamp: &AlifeObjectHangingLamp, section: Option<&Section>) -> Option<Self> {
    if !lamp.is_spawned_on_r2() || lamp.health <= 0.0 || Self::is_signal_rocket(object, section) {
      return None;
    }

    Some(Self {
      position: object.header.position,
      direction: object.header.direction,
      visual: object.inherited.get_visual().map(String::from),
      kind: if lamp.is_spot() {
        LightKind::Spot
      } else {
        LightKind::Point
      },
      color: Self::unpack_color(lamp.main_color),
      brightness: lamp.main_brightness,
      range: lamp.main_range,
      bone: lamp.light_bone.clone(),
      animation: lamp.color_animator.clone(),
      cone: lamp.spot_cone_angle,
      near: lamp.virtual_size,
      projector: lamp.light_texture.clone(),
      is_shadowed: section
        .and_then(|it| it.get_bool("shadow"))
        .unwrap_or_else(|| lamp.casts_shadow()),
      volumetric: LightVolumetric {
        is_asked: lamp.is_volumetric(),
        quality: lamp.volumetric_quality,
        intensity: lamp.volumetric_intensity,
        distance: lamp.volumetric_distance,
      },
      ambient: lamp.has_point_ambient().then(|| ObjectAmbientLight {
        bone: lamp.light_ambient_bone.clone(),
        power: lamp.ambient_power,
        range: lamp.ambient_radius,
        is_shadowed: section.and_then(|it| it.get_bool("ambient_shadow")).unwrap_or(false),
      }),
    })
  }

  /// Returns whether a lamp is a signal rocket, by its section's script binder, or by the vanilla section without
  /// configs.
  fn is_signal_rocket(object: &AlifeObject, section: Option<&Section>) -> bool {
    match section {
      Some(section) => section
        .get("script_binding")
        .is_some_and(|binding| binding.trim().eq_ignore_ascii_case(Self::SIGNAL_LIGHT_BINDING)),
      None => object.header.section == Self::SIGNAL_LIGHT_SECTION,
    }
  }

  /// Converts an `ARGB` colour to `RGB` in `[0, 1]`, `Fcolor(color)` without the alpha.
  fn unpack_color(color: u32) -> [f32; 3] {
    [16, 8, 0].map(|shift| ((color >> shift) & 0xFF) as f32 / 255.0)
  }
}
