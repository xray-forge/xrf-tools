use std::sync::Arc;

use xray_level::LevelDynamicLight;
use xray_light_anim::LightAnimFile;
use xray_spawn::{
  AlifeObject, AlifeObjectHangingLamp, AlifeObjectInherited, AlifeObjectItemArtefact, AlifeObjectTorridZone, ClsId,
};
use xrf_collections::HashMap;
use xrf_ltx::{Ltx, Section, read_engine_floats};
use xrf_math::Vector3d;

use crate::data::lights::light_animator_description::LightAnimatorDescription;
use crate::data::lights::light_description::LightDescription;
use crate::data::lights::light_kind::LightKind;
use crate::data::lights::light_motion::LightMotion;
use crate::data::lights::light_source::LightSource;
use crate::data::lights::light_volumetric::LightVolumetric;
use crate::data::lights::lights_description::LightsDescription;
use crate::data::visual::skeleton::bind_transform::BindTransform;
use crate::data::visual::skeleton::visual_rest_pose::VisualRestPose;
use crate::data::visual::skeleton::visual_transform::VisualTransform;
use crate::pack::visual_conversion::convert_vector;

/// Collects a level's lights as the engine would light with them: hanging lamps, zones, artefacts and the level file's
/// own.
pub struct LightsPacker<'a> {
  animations: Option<&'a LightAnimFile>,
  /// Resolved `system.ltx`, for the sections of spawned objects.
  sections: Option<&'a Ltx>,
  lights: Vec<LightDescription>,
  animators: Vec<LightAnimatorDescription>,
  /// Index of each animation looked up by name, or `None` for one the library lacks.
  animator_indices: HashMap<String, Option<u32>>,
  projectors: Vec<String>,
  projector_indices: HashMap<String, u32>,
}

impl<'a> LightsPacker<'a> {
  /// Script binder of a signal rocket (`bind_signal_light.script`), which turns its lamp off until a scripted launch.
  const SIGNAL_LIGHT_BINDING: &'static str = "bind_signal_light.init";

  /// Vanilla section of a signal rocket, used when there are no configs to read a binder from.
  const SIGNAL_LIGHT_SECTION: &'static str = "lights_signal_light";

  /// Projector of a spot that names none (`r2_rendertarget.cpp`).
  const DEFAULT_PROJECTOR: &'static str = "lights\\lights_spot01";

  /// Default `idle_light_range_delta` (`CCustomZone::Load`), and the only value the extended engine uses.
  const ZONE_RANGE_JITTER: f32 = 0.25;

  /// Default shaft quality, intensity and distance of a light (`light::light`).
  const VOLUMETRIC_DEFAULT: f32 = 1.0;

  /// Widest cone of a spot, in radians, which keeps its projection finite; the engines accept any cone.
  const MAX_CONE: f32 = 120.0 * std::f32::consts::PI / 180.0;

  /// Creates a packer that finds colour animations in `lanims.xr`; without it, no light is animated.
  pub fn new(animations: Option<&'a LightAnimFile>) -> Self {
    Self {
      animations,
      sections: None,
      lights: Vec::new(),
      animators: Vec::new(),
      animator_indices: HashMap::new(),
      projectors: Vec::new(),
      projector_indices: HashMap::new(),
    }
  }

  /// Sets the game's configs, which hold a zone's idle light, an artefact's trail light, and a lamp's `shadow` and
  /// `ambient_shadow`.
  pub fn with_sections(mut self, sections: &'a Ltx) -> Self {
    self.sections = Some(sections);
    self
  }

  /// Adds the lights of a level's spawned hanging lamps, zones and artefacts.
  ///
  /// `pose_visual` returns the rest pose of a visual by its name, or `None` for one that cannot be read. It is called
  /// for every lamp and lit artefact, so a caller reading from disk should cache.
  pub fn add_objects<'o>(
    &mut self,
    objects: impl IntoIterator<Item = &'o AlifeObject>,
    pose_visual: &mut dyn FnMut(&str) -> Option<Arc<VisualRestPose>>,
  ) {
    for object in objects {
      match &object.inherited {
        AlifeObjectInherited::CseAlifeObjectHangingLamp(lamp) => self.add_lamp(object, lamp, pose_visual),
        AlifeObjectInherited::CseAlifeAnomalousZone(_) | AlifeObjectInherited::CseAlifeZoneVisual(_) => {
          self.add_zone(object, None);
        }
        AlifeObjectInherited::CseAlifeTorridZone(zone) => self.add_zone(object, Some(zone)),
        AlifeObjectInherited::CseAlifeItemArtefact(_) => self.add_artefact(object, pose_visual),
        _ => {}
      }
    }
  }

  /// Adds the level file's own lights as shadowed points, except the sun; the engine draws them only with
  /// `r2_allow_r1_lights`.
  pub fn add_level_lights(&mut self, lights: &[LevelDynamicLight]) {
    for light in lights.iter().filter(|light| !light.is_sun()) {
      self.lights.push(LightDescription {
        kind: LightKind::Point,
        position: convert_vector(&light.position),
        direction: Vector3d::new(0.0, 0.0, 1.0),
        right: Vector3d::new(1.0, 0.0, 0.0),
        color: [light.diffuse.r, light.diffuse.g, light.diffuse.b],
        range: light.range,
        range_jitter: 0.0,
        cone: 0.0,
        near: 0.0,
        projector: None,
        animator: None,
        animator_scale: 0.0,
        is_shadowed: true,
        source: LightSource::Level,
        volumetric: None,
      });
    }
  }

  /// Returns the lights added, with their animators and projectors.
  pub fn pack(self) -> LightsDescription {
    LightsDescription {
      lights: self.lights,
      animators: self.animators,
      projectors: self.projectors,
    }
  }

  /// Adds a lamp's main light on its bone, and its ambient light when the lamp has one (`CHangingLamp::net_Spawn`).
  ///
  /// A lamp the engine does not spawn on R2, a broken one and a signal rocket add nothing.
  pub(crate) fn add_lamp(
    &mut self,
    object: &AlifeObject,
    lamp: &AlifeObjectHangingLamp,
    pose_visual: &mut dyn FnMut(&str) -> Option<Arc<VisualRestPose>>,
  ) {
    let section: Option<&Section> = self.find_section(&object.header.section);

    if !lamp.is_spawned_on_r2() || lamp.health <= 0.0 || self.is_signal_rocket(object, section) {
      return;
    }

    let visual: Option<Arc<VisualRestPose>> = object.inherited.get_visual().and_then(pose_visual);
    let pose: Option<&VisualRestPose> = visual.as_deref();
    let object_transform: VisualTransform =
      VisualTransform::of_spawn(&object.header.position, &object.header.direction);
    let main: VisualTransform = Self::place_on_bone(&object_transform, pose, &lamp.light_bone);
    let ambient: VisualTransform = if lamp.light_ambient_bone.eq_ignore_ascii_case(&lamp.light_bone) {
      main.clone()
    } else {
      Self::place_on_bone(&object_transform, pose, &lamp.light_ambient_bone)
    };
    let color: [f32; 3] = Self::unpack_color(lamp.main_color, lamp.main_brightness);
    let animator: Option<u32> = self.find_animator(&lamp.color_animator);
    let is_spot: bool = lamp.is_spot();
    let projector: Option<u32> = is_spot.then(|| {
      self.find_projector(if lamp.light_texture.is_empty() {
        Self::DEFAULT_PROJECTOR
      } else {
        &lamp.light_texture
      })
    });

    self.lights.push(LightDescription {
      kind: if is_spot { LightKind::Spot } else { LightKind::Point },
      position: main.c,
      direction: Self::get_direction(&main),
      right: main.i,
      color,
      range: lamp.main_range,
      range_jitter: 0.0,
      cone: lamp.spot_cone_angle.min(Self::MAX_CONE),
      near: lamp.virtual_size,
      projector,
      animator,
      animator_scale: lamp.main_brightness / 255.0,
      is_shadowed: section
        .and_then(|it| it.get_bool("shadow"))
        .unwrap_or_else(|| lamp.casts_shadow()),
      source: LightSource::Lamp,
      volumetric: Some(LightVolumetric {
        is_asked: lamp.is_volumetric(),
        quality: lamp.volumetric_quality,
        intensity: lamp.volumetric_intensity,
        distance: lamp.volumetric_distance,
      }),
    });

    if lamp.has_point_ambient() {
      self.lights.push(LightDescription {
        kind: LightKind::Point,
        position: ambient.c,
        direction: Self::get_direction(&ambient),
        right: ambient.i,
        color: color.map(|channel| channel * lamp.ambient_power),
        range: lamp.ambient_radius,
        range_jitter: 0.0,
        cone: 0.0,
        near: 0.0,
        projector: None,
        animator,
        animator_scale: lamp.main_brightness / 255.0 * lamp.ambient_power,
        is_shadowed: section.and_then(|it| it.get_bool("ambient_shadow")).unwrap_or(false),
        source: LightSource::Lamp,
        // The extended engine asks for the ambient light's shafts by the section's `ambient_volumetric`, which its
        // forcing overrides; the vanilla engine never does. Neither sets their values.
        volumetric: Some(LightVolumetric {
          is_asked: false,
          quality: Self::VOLUMETRIC_DEFAULT,
          intensity: Self::VOLUMETRIC_DEFAULT,
          distance: Self::VOLUMETRIC_DEFAULT,
        }),
      });
    }
  }

  /// Adds a zone's idle light, a point `idle_light_height` over the zone (`CCustomZone::Load` and `StartIdleLight`).
  ///
  /// The animation alone gives its colour. A torrid zone's light follows the zone's motion and goes out in slow mode
  /// (`CTorridZone::light_in_slow_mode`). A zone whose animation the library lacks adds nothing, because the engine
  /// would refuse it.
  pub(crate) fn add_zone(&mut self, object: &AlifeObject, torrid: Option<&AlifeObjectTorridZone>) {
    let Some(section) = self.find_section(&object.header.section) else {
      return;
    };

    if section.get_bool("idle_light") != Some(true) {
      return;
    }

    let Some(range) = section.get_f32("idle_light_range") else {
      return;
    };
    let range_jitter: f32 = section
      .get_f32("idle_light_range_delta")
      .unwrap_or(Self::ZONE_RANGE_JITTER);
    let height: f32 = section.get_f32("idle_light_height").unwrap_or(0.0);
    let is_shadowed: bool = section.get_bool("idle_light_shadow").unwrap_or(true);
    let Some(animator) = section
      .get("idle_light_anim")
      .map(str::trim)
      .and_then(|name| self.find_animator(name))
    else {
      return;
    };
    let position: Vector3d = Vector3d::new(
      object.header.position.x,
      object.header.position.y + height,
      object.header.position.z,
    );
    // The vanilla engine sets no shaft values for a zone. The extended engine reads the section's, then overrides them
    // by its forcing.
    let volumetric: Option<LightVolumetric> =
      (section.get_bool("idle_light_volumetric") == Some(true)).then_some(LightVolumetric {
        is_asked: true,
        quality: Self::VOLUMETRIC_DEFAULT,
        intensity: Self::VOLUMETRIC_DEFAULT,
        distance: Self::VOLUMETRIC_DEFAULT,
      });

    self.lights.push(LightDescription {
      kind: LightKind::Point,
      position: convert_vector(&position),
      direction: Vector3d::new(0.0, 0.0, 1.0),
      right: Vector3d::new(1.0, 0.0, 0.0),
      color: [0.0, 0.0, 0.0],
      range,
      range_jitter,
      cone: 0.0,
      near: 0.0,
      projector: None,
      animator: Some(animator),
      animator_scale: 1.0 / 255.0,
      is_shadowed,
      // A `Z_CFIRE` section makes the client object a `CZoneCampfire`, which no motion moves, whatever its spawn.
      source: if section.get("class").and_then(ClsId::from_class_name) == Some(ClsId::ZCFire) {
        LightSource::Campfire {
          id: object.header.spawn_id,
        }
      } else {
        LightSource::Zone {
          id: object.header.spawn_id,
          motion: torrid.and_then(|zone| zone.motion.get_name()).map(|name| LightMotion {
            name: name.to_owned(),
            height,
          }),
          is_lit_in_slow_mode: torrid.is_none(),
        }
      },
      volumetric,
    });
  }

  /// Adds an artefact's trail light when its section sets `lights_enabled` (`CArtefact::Load` and `StartLights`).
  ///
  /// The light is an unanimated point with the raw `trail_light_color` and `trail_light_range`, shadowed only by
  /// `idle_light_shadow`. A held artefact adds nothing (`OnH_A_Chield`), nor does one without a range or three colour
  /// values, which the engine would refuse.
  ///
  /// The engine places the light at the object's origin, under the model. It is placed at the visual's root bone
  /// instead, the middle of the artefact, or at the origin when the visual cannot be read.
  pub(crate) fn add_artefact(
    &mut self,
    object: &AlifeObject,
    pose_visual: &mut dyn FnMut(&str) -> Option<Arc<VisualRestPose>>,
  ) {
    if object.header.has_parent() {
      return;
    }

    let Some(section) = self.find_section(&object.header.section) else {
      return;
    };

    if section.get_bool("lights_enabled") != Some(true) {
      return;
    }

    let Some(range) = section.get_f32("trail_light_range") else {
      return;
    };
    let Some(&[red, green, blue]) = section
      .get("trail_light_color")
      .map(|value| read_engine_floats(value, 3))
      .as_deref()
    else {
      return;
    };
    let object_transform: VisualTransform =
      VisualTransform::of_spawn(&object.header.position, &object.header.direction);
    // Both the root bone and the object's transform are in renderer space.
    let position: Vector3d = object
      .inherited
      .get_visual()
      .and_then(pose_visual)
      .and_then(|pose| pose.get_root().map(|root| object_transform.apply_to_point(&root.c)))
      .unwrap_or(object_transform.c);

    self.lights.push(LightDescription {
      kind: LightKind::Point,
      position,
      direction: Vector3d::new(0.0, 0.0, 1.0),
      right: Vector3d::new(1.0, 0.0, 0.0),
      color: [red, green, blue],
      range,
      range_jitter: 0.0,
      cone: 0.0,
      near: 0.0,
      projector: None,
      animator: None,
      animator_scale: 0.0,
      is_shadowed: section.get_bool("idle_light_shadow").unwrap_or(false),
      source: LightSource::Artefact {
        is_detector_hidden: AlifeObjectItemArtefact::is_detector_hidden(section),
      },
      // The vanilla engine never sets an artefact's shafts. The extended engine reads `idle_light_volumetric`, which no
      // shipped artefact sets.
      volumetric: None,
    });
  }

  /// Returns whether a lamp is a signal rocket, by its section's script binder, or by the vanilla section without
  /// configs.
  fn is_signal_rocket(&self, object: &AlifeObject, section: Option<&Section>) -> bool {
    match self.sections {
      Some(_) => section
        .and_then(|it| it.get("script_binding"))
        .is_some_and(|binding| binding.trim().eq_ignore_ascii_case(Self::SIGNAL_LIGHT_BINDING)),
      None => object.header.section == Self::SIGNAL_LIGHT_SECTION,
    }
  }

  /// Finds the section of a spawned object; the reference does not borrow the packer.
  fn find_section(&self, name: &str) -> Option<&'a Section> {
    self.sections?.section(name)
  }

  /// Finds an animation by its exact name (`LALib.FindItem`) and adds it on first use.
  fn find_animator(&mut self, name: &str) -> Option<u32> {
    if let Some(index) = self.animator_indices.get(name) {
      return *index;
    }

    let animations: Option<&LightAnimFile> = self.animations;
    let found: Option<u32> = animations
      .and_then(|file| file.find_item(name).map(|item| (file, item)))
      .map(|(file, item)| {
        self.animators.push(LightAnimatorDescription::of(item, file.is_bgr()));

        (self.animators.len() - 1) as u32
      });

    self.animator_indices.insert(name.to_owned(), found);

    found
  }

  fn find_projector(&mut self, reference: &str) -> u32 {
    if let Some(index) = self.projector_indices.get(reference) {
      return *index;
    }

    let index: u32 = self.projectors.len() as u32;

    self.projectors.push(reference.to_owned());
    self.projector_indices.insert(reference.to_owned(), index);

    index
  }

  /// Returns `XFORM() * LL_GetTransform(bone)` in renderer space, or the object's transform when the visual lacks the
  /// bone.
  fn place_on_bone(object: &VisualTransform, pose: Option<&VisualRestPose>, bone: &str) -> VisualTransform {
    pose
      .filter(|_| !bone.is_empty())
      .and_then(|pose| pose.find(bone))
      .map_or_else(
        || object.clone(),
        |it| {
          BindTransform::from_renderer_space(it)
            .then(&BindTransform::from_renderer_space(object))
            .to_visual()
        },
      )
  }

  /// Returns the light's direction, the engine's `xf.k`, in renderer space.
  ///
  /// Mirroring a transform negates the `x` and `y` of its third axis, so negating the axis gives the converted `k`.
  fn get_direction(transform: &VisualTransform) -> Vector3d {
    Vector3d::new(-transform.k.x, -transform.k.y, -transform.k.z)
  }

  /// Converts an `ARGB` colour to `RGB` in `[0, 1]` times `brightness`, `Fcolor(color)` without the alpha.
  fn unpack_color(color: u32, brightness: f32) -> [f32; 3] {
    [16, 8, 0].map(|shift| ((color >> shift) & 0xFF) as f32 / 255.0 * brightness)
  }
}
