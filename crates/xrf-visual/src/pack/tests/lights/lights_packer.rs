use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;

use xray_level::LevelDynamicLight;
use xray_light_anim::{LightAnimFile, LightAnimItem, LightAnimKey};
use xray_ogf::OgfFile;
use xray_ogf::fixtures::OgfSkeletonFixture;
use xray_spawn::{
  AlifeObject, AlifeObjectAbstract, AlifeObjectCustomZone, AlifeObjectDynamicVisual, AlifeObjectHangingLamp,
  AlifeObjectInherited, AlifeObjectItem, AlifeObjectItemArtefact, AlifeObjectMotion, AlifeObjectSkeleton,
  AlifeObjectSpaceRestrictor, AlifeObjectTorridZone, ClsId, GameVertexId, LastSpawnTime, Shape, SpawnId,
  SpawnPacketHeader,
};
use xrf_ltx::Ltx;
use xrf_math::glam::Mat4;
use xrf_math::{Color, Sphere, Vector3d};

use crate::data::lights::light_description::LightDescription;
use crate::data::lights::light_group_id::LightGroupId;
use crate::data::lights::light_kind::LightKind;
use crate::data::lights::light_motion::LightMotion;
use crate::data::lights::light_source::LightSource;
use crate::data::lights::light_volumetric::LightVolumetric;
use crate::data::lights::object_light::ObjectLight;
use crate::data::visual::skeleton::visual_rest_pose::VisualRestPose;
use crate::data::visual::skeleton::visual_transform::VisualTransform;
use crate::pack::lights::lights_packer::LightsPacker;
use crate::pack::tests::fixtures::{MODEL_TYPE_SKELETON_ANIM, bones, vector, visual};
use crate::pack::visual::visual_packer::VisualPacker;
use crate::pack::visual::visual_skeleton::VisualSkeleton;

const FLAG_CAST_SHADOW: u16 = AlifeObjectHangingLamp::FLAG_CAST_SHADOW;
const FLAG_R2: u16 = AlifeObjectHangingLamp::FLAG_R2;
const FLAG_SPOT: u16 = AlifeObjectHangingLamp::FLAG_SPOT;
const FLAG_POINT_AMBIENT: u16 = AlifeObjectHangingLamp::FLAG_POINT_AMBIENT;
const FLAG_VOLUMETRIC: u16 = AlifeObjectHangingLamp::FLAG_VOLUMETRIC;

fn assert_close(actual: &Vector3d, expected: Vector3d) {
  assert!(
    (actual.x - expected.x).abs() < 1e-5
      && (actual.y - expected.y).abs() < 1e-5
      && (actual.z - expected.z).abs() < 1e-5,
    "expected {expected:?}, got {actual:?}"
  );
}

fn lamp(flags: u16, game_vertex_id: u32) -> AlifeObjectHangingLamp {
  AlifeObjectHangingLamp {
    base: AlifeObjectDynamicVisual {
      base: AlifeObjectAbstract {
        game_vertex_id: GameVertexId(game_vertex_id),
        distance: 0.0,
        direct_control: 1,
        level_vertex_id: 0,
        flags: 0,
        custom_data: String::new(),
        story_id: u32::MAX,
        spawn_story_id: u32::MAX,
      },
      visual_name: String::from("dynamics\\light\\light_lamp"),
      visual_flags: 0,
    },
    skeleton: AlifeObjectSkeleton {
      name: String::from("$editor"),
      flags: 0,
      source_id: u16::MAX,
    },
    main_color: 0xFF80_4020,
    main_brightness: 2.0,
    color_animator: String::new(),
    main_range: 8.0,
    light_flags: flags,
    startup_animation: String::from("$editor"),
    fixed_bones: String::new(),
    health: 1.0,
    virtual_size: 0.1,
    ambient_radius: 3.0,
    ambient_power: 0.25,
    ambient_texture: String::new(),
    light_texture: String::new(),
    light_bone: String::from("bone_lamp"),
    spot_cone_angle: 2.0,
    glow_texture: String::new(),
    glow_radius: 0.7,
    light_ambient_bone: String::from("bone_omni"),
    volumetric_quality: 1.0,
    volumetric_intensity: 1.0,
    volumetric_distance: 1.0,
  }
}

fn object(name: &str, lamp: AlifeObjectHangingLamp) -> AlifeObject {
  AlifeObject {
    header: SpawnPacketHeader {
      id: u16::MAX,
      net_action: 1,
      section: String::from("lights_hanging_lamp"),
      name: String::from(name),
      script_game_id: 0,
      script_rp: 0,
      position: vector(10.0, 2.0, 5.0),
      // A quarter turn about y, which `setXYZ` reads as a heading of pi/2 and which turns +z to -x.
      direction: vector(0.0, FRAC_PI_2, 0.0),
      respawn_time: 0,
      parent_id: u16::MAX,
      phantom_id: u16::MAX,
      script_flags: 0,
      version: 128,
      game_type: 0,
      script_version: 12,
      client_data: Vec::new(),
      spawn_id: SpawnId(0),
    },
    clsid: ClsId::SoHLamp,
    inherited: AlifeObjectInherited::CseAlifeObjectHangingLamp(Box::new(lamp)),
  }
}

fn lamp_visual() -> OgfFile {
  OgfFile {
    bones: Some(bones(&[
      ("root", ""),
      ("bone_lamp", "root"),
      ("bone_omni", "bone_lamp"),
    ])),
    ik_data: Some(xray_ogf::OgfIkDataChunk {
      bones: vec![
        OgfSkeletonFixture::render_bind(vector(0.0, 0.0, 0.0), vector(0.0, 0.0, 0.0)),
        OgfSkeletonFixture::render_bind(vector(0.0, 0.0, 0.0), vector(0.0, 1.0, 0.0)),
        OgfSkeletonFixture::render_bind(vector(0.0, 0.0, 0.0), vector(0.0, -0.5, 0.0)),
      ],
    }),
    ..visual(MODEL_TYPE_SKELETON_ANIM)
  }
}

fn lamp_pose() -> Arc<VisualRestPose> {
  Arc::new(
    VisualSkeleton::get_rest_pose(&VisualPacker::pack(&lamp_visual()).description.bones)
      .expect("the lamp's bind pose to resolve"),
  )
}

fn pack_one(object: &AlifeObject, animations: Option<&LightAnimFile>) -> Vec<LightDescription> {
  let AlifeObjectInherited::CseAlifeObjectHangingLamp(lamp) = &object.inherited else {
    unreachable!()
  };
  let mut packer: LightsPacker<'_> = LightsPacker::new(animations);

  packer.add_lamp(object, lamp, &mut |_| Some(lamp_pose()));
  packer.pack()
}

#[test]
fn places_a_spot_on_its_bone_turned_with_the_object_into_renderer_space() {
  let lights: Vec<LightDescription> = pack_one(&object("lamp", lamp(FLAG_R2 | FLAG_SPOT | FLAG_CAST_SHADOW, 0)), None);
  let light: &LightDescription = &lights[0];

  assert_eq!(lights.len(), 1);
  assert_eq!(light.kind, LightKind::Spot);
  // One metre up to the bone, with the engine's z negated.
  assert_close(&light.position, vector(10.0, 3.0, -5.0));
  // The bone's third axis, turned from +z to -x.
  assert_close(&light.direction, vector(-1.0, 0.0, 0.0));
  assert_close(&light.right, vector(0.0, 0.0, -1.0));
  assert_eq!(
    light.color,
    [128.0 / 255.0 * 2.0, 64.0 / 255.0 * 2.0, 32.0 / 255.0 * 2.0]
  );
  assert_eq!(light.range, 8.0);
  assert_eq!(light.cone, 2.0);
  assert_eq!(light.near, 0.1);
  assert!(light.is_shadowed);
  assert_eq!(light.source, LightSource::Lamp);
  // The engine's default projector.
  assert_eq!(light.projector.as_deref(), Some("lights\\lights_spot01"));
}

// Placing the light later must light as placing it at once does, whichever way the object is turned.
#[test]
fn places_a_light_of_its_object_where_the_whole_lamp_would_have_it() {
  let mut turned: AlifeObject = object("lamp", lamp(FLAG_R2 | FLAG_SPOT | FLAG_POINT_AMBIENT, 0));

  turned.header.direction = vector(0.4, -1.1, 0.7);

  let whole: Vec<LightDescription> = pack_one(&turned, None);
  let AlifeObjectInherited::CseAlifeObjectHangingLamp(hanging) = &turned.inherited else {
    unreachable!()
  };
  let light: ObjectLight = ObjectLight::of_lamp(&turned, hanging, None).expect("a lamp that is lit");
  let place: Mat4 =
    Mat4::from_cols_array(&VisualTransform::of_spawn(&turned.header.position, &turned.header.direction).to_matrix());
  let own: Vec<LightDescription> = LightsPacker::new(None).describe_own_light(&light, Some(&lamp_pose()));

  assert_eq!([own.len(), whole.len()], [2, 2]);

  for (own, whole) in own.iter().zip(&whole) {
    let placed: LightDescription = own.placed_at(&place);

    assert_close(&placed.position, whole.position);
    assert_close(&placed.direction, whole.direction);
    assert_close(&placed.right, whole.right);
    assert_eq!([placed.range, placed.cone], [whole.range, whole.cone]);
  }
}

#[test]
fn lights_nothing_for_a_lamp_the_engine_does_not_spawn_on_r2_one_already_broken_or_a_signal_rocket() {
  let mut broken: AlifeObjectHangingLamp = lamp(FLAG_R2, 0);

  broken.health = 0.0;

  assert!(pack_one(&object("r1 only", lamp(FLAG_SPOT, 0)), None).is_empty());
  assert!(pack_one(&object("broken", broken), None).is_empty());

  let mut rocket: AlifeObject = object("signal", lamp(FLAG_R2, 0));

  rocket.header.section = String::from("lights_signal_light");

  assert!(pack_one(&rocket, None).is_empty());
}

#[test]
fn adds_the_ambient_point_on_its_own_bone_at_the_ambient_power_unshadowed() {
  let lights: Vec<LightDescription> = pack_one(
    &object("lamp", lamp(FLAG_R2 | FLAG_CAST_SHADOW | FLAG_POINT_AMBIENT, 0)),
    None,
  );
  let [main, ambient] = lights.as_slice() else {
    panic!("expected two lights, got {lights:?}")
  };

  assert_eq!(main.kind, LightKind::Point);
  assert_eq!(main.projector, None);
  assert_eq!(ambient.kind, LightKind::Point);
  assert_close(&ambient.position, vector(10.0, 2.5, -5.0));
  assert_eq!(ambient.range, 3.0);
  assert_eq!(ambient.color, main.color.map(|channel| channel * 0.25));
  assert!(!ambient.is_shadowed);
  assert_eq!(ambient.source, LightSource::Lamp);
  assert_eq!(ambient.animator_scale, main.animator_scale * 0.25);
}

#[test]
fn stands_a_lamp_whose_visual_lacks_the_bone_at_the_object_itself() {
  let mut unboned: AlifeObjectHangingLamp = lamp(FLAG_R2, 0);

  unboned.light_bone = String::from("bone_missing");

  let lights: Vec<LightDescription> = pack_one(&object("lamp", unboned), None);

  assert_close(&lights[0].position, vector(10.0, 2.0, -5.0));
}

#[test]
fn lights_each_lamp_of_the_objects_by_the_visual_it_names() {
  let mut second: AlifeObject = object("second", lamp(FLAG_R2, 1));

  second.header.position = vector(20.0, 2.0, 5.0);

  let objects: Vec<AlifeObject> = vec![object("first", lamp(FLAG_R2, 0)), second];
  let mut packer: LightsPacker<'_> = LightsPacker::new(None);
  let mut reads: Vec<String> = Vec::new();

  packer.add_objects(&objects, &mut |name| {
    reads.push(name.to_owned());

    Some(lamp_pose())
  });

  let lights: Vec<LightDescription> = packer.pack();

  assert_eq!(lights.len(), 2);
  assert_close(&lights[0].position, vector(10.0, 3.0, -5.0));
  assert_close(&lights[1].position, vector(20.0, 3.0, -5.0));
  assert_eq!(reads, vec![String::from("dynamics\\light\\light_lamp"); 2]);
}

#[test]
fn asks_for_no_visual_where_a_lamp_names_none() {
  let mut unnamed: AlifeObjectHangingLamp = lamp(FLAG_R2, 0);

  unnamed.base.visual_name = String::new();

  let mut packer: LightsPacker<'_> = LightsPacker::new(None);
  let mut reads: usize = 0;

  packer.add_objects(&[object("lamp", unnamed)], &mut |_| {
    reads += 1;

    Some(lamp_pose())
  });

  assert_eq!(reads, 0);
  assert_close(&packer.pack()[0].position, vector(10.0, 2.0, -5.0));
}

#[test]
fn shares_an_animation_between_its_lights_and_takes_a_version_0_library_as_bgr() {
  let item = |name: &str| LightAnimItem {
    name: String::from(name),
    fps: 15.0,
    frame_count: 30,
    keys: vec![
      LightAnimKey {
        frame: 20,
        color: 0x0011_2233,
      },
      LightAnimKey {
        frame: 0,
        color: 0x00AA_BBCC,
      },
    ],
  };
  let animated = |animator: &str| {
    let mut animated: AlifeObjectHangingLamp = lamp(FLAG_R2, 0);

    animated.color_animator = String::from(animator);

    animated
  };

  for (version, expected) in [(0, [0x33_u8, 0x22, 0x11]), (1, [0x11, 0x22, 0x33])] {
    let animations: LightAnimFile = LightAnimFile {
      version,
      items: vec![item("light\\idle")],
    };
    let mut packer: LightsPacker<'_> = LightsPacker::new(Some(&animations));

    for (name, animator) in [("a", "light\\idle"), ("b", "light\\idle"), ("c", "light\\missing")] {
      let object: AlifeObject = object(name, animated(animator));
      let AlifeObjectInherited::CseAlifeObjectHangingLamp(lamp) = &object.inherited else {
        unreachable!()
      };

      packer.add_lamp(&object, lamp, &mut |_| Some(lamp_pose()));
    }

    let lights: Vec<LightDescription> = packer.pack();

    assert_eq!(
      lights.iter().map(|it| it.animator.is_some()).collect::<Vec<bool>>(),
      vec![true, true, false]
    );

    let [Some(first), Some(second)] = [&lights[0].animator, &lights[1].animator] else {
      unreachable!()
    };

    assert!(Arc::ptr_eq(first, second));
    assert_eq!(first.keys.iter().map(|it| it.frame).collect::<Vec<_>>(), vec![0, 20]);
    assert_eq!(first.keys[1].color, expected.map(f32::from));
    assert_eq!(lights[0].animator_scale, 2.0 / 255.0);
  }
}

#[test]
fn keeps_the_level_files_point_lights_and_leaves_its_sun() {
  let light = |kind: u32| LevelDynamicLight {
    controller: 0,
    kind,
    diffuse: Color::new(0.5, 0.25, 1.0, 1.0),
    specular: Color::default(),
    ambient: Color::default(),
    position: vector(1.0, 2.0, 3.0),
    direction: vector(0.0, -1.0, 0.0),
    range: 12.0,
    falloff: 0.0,
    attenuation_0: 1.0,
    attenuation_1: 0.0,
    attenuation_2: 0.0,
    theta: 0.0,
    phi: 0.0,
  };
  let mut packer: LightsPacker<'_> = LightsPacker::new(None);

  // The loader turns every light except the sun into a point, spots included.
  packer.add_level_lights(&[
    light(LevelDynamicLight::KIND_DIRECTIONAL),
    light(LevelDynamicLight::KIND_SPOT),
  ]);

  let lights: Vec<LightDescription> = packer.pack();
  let [only] = lights.as_slice() else {
    panic!("expected one light, got {lights:?}")
  };

  assert_eq!(only.kind, LightKind::Point);
  assert_close(&only.position, vector(1.0, 2.0, -3.0));
  assert_eq!(only.color, [0.5, 0.25, 1.0]);
  assert_eq!(only.range, 12.0);
  assert!(only.is_shadowed);
  assert_eq!(only.source, LightSource::Level);
  assert_eq!(only.volumetric, None);
}

fn sections() -> Ltx {
  Ltx::read_from_str(
    r"
[campfire]
class = Z_CFIRE
idle_light = on
idle_light_range = 8
idle_light_anim = koster_00
idle_light_height = 0.7

[fireball]
idle_light = on
idle_light_range = 8
idle_light_anim = koster_00
idle_light_height = 0.7

[zone_quiet]
idle_light = off
idle_light_range = 8
idle_light_anim = koster_00

[zone_volumetric]
idle_light = on
idle_light_range = 6
idle_light_anim = koster_00
idle_light_volumetric = true
idle_light_volumetric_quality = 0.3
idle_light_volumetric_intensity = 0.4

[zone_unanimated]
idle_light = on
idle_light_range = 3
idle_light_anim = light\missing

[lights_hanging_lamp]
shadow = off

[lights_shadowed_ambient]
ambient_shadow = on

[flare_rocket]
script_binding = bind_signal_light.init

[lights_signal_light]
script_binding = bind_dynamic_light.init

[af_base]
can_be_controlled = true
af_rank = 1
idle_light_shadow = false

[af_unlit]:af_base
lights_enabled = false

[af_lit]:af_base
lights_enabled = true
trail_light_color = 0.9,0.4,0.2 ; 0.9,0.5,0.5
trail_light_range = 2.0

[af_junk]:af_base
af_rank = 0
lights_enabled = true
trail_light_color = 0.4,0.4,0.4
trail_light_range = 1.0
idle_light_shadow = true

[af_two_fields]:af_base
lights_enabled = true
trail_light_color = 0.4,0.4
trail_light_range = 1.0

[af_rangeless]:af_base
lights_enabled = true
trail_light_color = 0.4,0.4,0.4
",
  )
  .and_then(Ltx::into_inherited)
  .expect("the sections to parse and inherit, as the game's resolved configs do")
}

fn animations() -> LightAnimFile {
  LightAnimFile {
    version: 1,
    items: vec![LightAnimItem {
      name: String::from("koster_00"),
      fps: 15.0,
      frame_count: 30,
      keys: vec![LightAnimKey {
        frame: 0,
        color: 0x00FF_8000,
      }],
    }],
  }
}

#[test]
fn lights_a_zone_its_section_lights_over_it_by_its_animation_alone() {
  let ltx: Ltx = sections();
  let animations: LightAnimFile = animations();
  let mut packer: LightsPacker<'_> = LightsPacker::new(Some(&animations)).with_sections(&ltx);

  for section in ["campfire", "zone_quiet", "zone_unanimated"] {
    let mut zone: AlifeObject = object(section, lamp(FLAG_R2, 0));

    zone.header.spawn_id = SpawnId(7);
    zone.header.section = String::from(section);
    packer.add_zone(&zone, None);
  }

  let lights: Vec<LightDescription> = packer.pack();
  let [fire] = lights.as_slice() else {
    panic!("expected the campfire alone, got {lights:?}")
  };

  assert_eq!(fire.kind, LightKind::Point);
  assert_close(&fire.position, vector(10.0, 2.7, -5.0));
  assert_eq!(fire.range, 8.0);
  assert_eq!(fire.range_jitter, 0.25);
  assert!(fire.animator.is_some());
  assert_eq!(fire.animator_scale, 1.0 / 255.0);
  // `idle_light_shadow` is on by default.
  assert!(fire.is_shadowed);
  assert_eq!(fire.source, LightSource::Campfire { id: SpawnId(7) });
}

fn torrid(shape: Shape, custom_data: &str) -> AlifeObjectTorridZone {
  AlifeObjectTorridZone {
    base: AlifeObjectCustomZone {
      base: AlifeObjectSpaceRestrictor {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId(0),
          distance: 0.0,
          direct_control: 0,
          level_vertex_id: 0,
          flags: 0,
          custom_data: String::from(custom_data),
          story_id: u32::MAX,
          spawn_story_id: u32::MAX,
        },
        shape: vec![shape],
        restrictor_type: 0,
      },
      max_power: 1.0,
      owner_id: u32::MAX,
      enabled_time: 0,
      disabled_time: 0,
      start_time_shift: 0,
    },
    motion: AlifeObjectMotion {
      motion_name: String::from("camera_effects\\fireball.anm"),
    },
    last_spawn_time: LastSpawnTime::Absent,
  }
}

// The `campfire` section makes the engine's object a campfire, which no motion moves, whatever its spawn.
#[test]
fn carries_a_torrid_zones_light_along_its_motion() {
  let ltx: Ltx = sections();
  let animations: LightAnimFile = animations();
  let mut packer: LightsPacker<'_> = LightsPacker::new(Some(&animations)).with_sections(&ltx);
  // The zone's quarter turn puts this offset along the engine's -x.
  let torrid: AlifeObjectTorridZone = torrid(
    Shape::Sphere(Sphere {
      center: vector(0.0, 0.0, 1.0),
      radius: 3.0,
    }),
    "",
  );

  for section in ["fireball", "campfire"] {
    let mut zone: AlifeObject = object(section, lamp(FLAG_R2, 0));

    zone.header.spawn_id = SpawnId(7);
    zone.header.section = String::from(section);
    packer.add_zone(&zone, Some(&torrid));
  }

  let lights: Vec<LightDescription> = packer.pack();
  let [fireball, campfire] = lights.as_slice() else {
    panic!("expected the two zones' lights, got {lights:?}")
  };

  assert_eq!(
    fireball.source.get_motion(),
    Some(&LightMotion {
      name: String::from("camera_effects\\fireball.anm"),
      height: 0.7,
    })
  );

  assert_eq!(fireball.source.get_group(), Some(LightGroupId(7)));
  assert_eq!(campfire.source, LightSource::Campfire { id: SpawnId(7) });
}

#[test]
fn keeps_a_still_zones_light_on_in_slow_mode() {
  let ltx: Ltx = sections();
  let animations: LightAnimFile = animations();
  let mut packer: LightsPacker<'_> = LightsPacker::new(Some(&animations)).with_sections(&ltx);
  let mut zone: AlifeObject = object("fireball", lamp(FLAG_R2, 0));

  zone.header.spawn_id = SpawnId(9);
  zone.header.section = String::from("fireball");
  packer.add_zone(&zone, None);

  let lights: Vec<LightDescription> = packer.pack();

  assert_eq!(
    lights[0].source,
    LightSource::Zone {
      id: SpawnId(9),
      motion: None,
      is_lit_in_slow_mode: true,
    }
  );
  assert_eq!(lights[0].source.get_group(), None);
}

#[test]
fn lights_no_zone_without_a_library_to_find_its_animation_in() {
  let ltx: Ltx = sections();
  let mut packer: LightsPacker<'_> = LightsPacker::new(None).with_sections(&ltx);
  let mut zone: AlifeObject = object("campfire", lamp(FLAG_R2, 0));

  zone.header.section = String::from("campfire");
  packer.add_zone(&zone, None);

  let lights: Vec<LightDescription> = packer.pack();

  assert!(lights.is_empty());
}

#[test]
fn takes_a_lamps_own_section_shadow_over_its_flag() {
  let ltx: Ltx = sections();
  let object: AlifeObject = object("lamp", lamp(FLAG_R2 | FLAG_CAST_SHADOW, 0));
  let AlifeObjectInherited::CseAlifeObjectHangingLamp(lamp) = &object.inherited else {
    unreachable!()
  };
  let mut packer: LightsPacker<'_> = LightsPacker::new(None).with_sections(&ltx);

  packer.add_lamp(&object, lamp, &mut |_| Some(lamp_pose()));

  assert!(!packer.pack()[0].is_shadowed);
}

#[test]
fn shadows_the_ambient_point_where_its_section_asks() {
  let ltx: Ltx = sections();
  let mut object: AlifeObject = object("lamp", lamp(FLAG_R2 | FLAG_POINT_AMBIENT, 0));

  object.header.section = String::from("lights_shadowed_ambient");

  let AlifeObjectInherited::CseAlifeObjectHangingLamp(lamp) = &object.inherited else {
    unreachable!()
  };
  let mut packer: LightsPacker<'_> = LightsPacker::new(None).with_sections(&ltx);

  packer.add_lamp(&object, lamp, &mut |_| Some(lamp_pose()));

  let lights: Vec<LightDescription> = packer.pack();
  let [main, ambient] = lights.as_slice() else {
    panic!("expected two lights, got {lights:?}")
  };

  // The main light follows its spawn flag, which this lamp leaves unset.
  assert!(!main.is_shadowed);
  assert!(ambient.is_shadowed);
}

#[test]
fn knows_a_signal_rocket_by_its_binder_where_the_configs_are_read() {
  let ltx: Ltx = sections();
  let mut packer: LightsPacker<'_> = LightsPacker::new(None).with_sections(&ltx);

  // A rocket under a section of its own, and the vanilla rocket section bound to a lamp that stays lit.
  for (section, x) in [("flare_rocket", 10.0), ("lights_signal_light", 20.0)] {
    let mut object: AlifeObject = object(section, lamp(FLAG_R2, 0));

    object.header.section = String::from(section);
    object.header.position = vector(x, 2.0, 5.0);

    let AlifeObjectInherited::CseAlifeObjectHangingLamp(lamp) = &object.inherited else {
      unreachable!()
    };

    packer.add_lamp(&object, lamp, &mut |_| Some(lamp_pose()));
  }

  let lights: Vec<LightDescription> = packer.pack();
  let [lit] = lights.as_slice() else {
    panic!("expected the rebound lamp alone, got {lights:?}")
  };

  assert_close(&lit.position, vector(20.0, 3.0, -5.0));
}

#[test]
fn sets_a_lamps_shafts_asked_by_its_flag_and_its_ambients_unasked() {
  let mut asking: AlifeObjectHangingLamp = lamp(FLAG_R2 | FLAG_CAST_SHADOW | FLAG_POINT_AMBIENT | FLAG_VOLUMETRIC, 0);

  asking.volumetric_quality = 0.5;
  asking.volumetric_intensity = 2.0;
  asking.volumetric_distance = 0.75;

  let lights: Vec<LightDescription> = pack_one(&object("lamp", asking), None);
  let [main, ambient] = lights.as_slice() else {
    panic!("expected two lights, got {lights:?}")
  };

  assert_eq!(
    main.volumetric,
    Some(LightVolumetric {
      is_asked: true,
      quality: 0.5,
      intensity: 2.0,
      distance: 0.75,
    })
  );
  assert_eq!(
    ambient.volumetric,
    Some(LightVolumetric {
      is_asked: false,
      quality: 1.0,
      intensity: 1.0,
      distance: 1.0,
    })
  );

  let quiet: Vec<LightDescription> = pack_one(&object("lamp", lamp(FLAG_R2 | FLAG_CAST_SHADOW, 0)), None);

  assert_eq!(quiet[0].volumetric.as_ref().map(|it| it.is_asked), Some(false));
}

#[test]
fn sets_a_zones_shafts_only_where_its_section_asks() {
  let ltx: Ltx = sections();
  let animations: LightAnimFile = animations();
  let mut packer: LightsPacker<'_> = LightsPacker::new(Some(&animations)).with_sections(&ltx);

  for section in ["campfire", "zone_volumetric"] {
    let mut zone: AlifeObject = object(section, lamp(FLAG_R2, 0));

    zone.header.section = String::from(section);
    packer.add_zone(&zone, None);
  }

  let lights: Vec<LightDescription> = packer.pack();
  let [fire, volumetric] = lights.as_slice() else {
    panic!("expected two zones' lights, got {lights:?}")
  };

  assert_eq!(fire.volumetric, None);
  assert!(matches!(
    volumetric.source,
    LightSource::Zone {
      motion: None,
      is_lit_in_slow_mode: true,
      ..
    }
  ));
  assert_eq!(
    volumetric.volumetric,
    Some(LightVolumetric {
      is_asked: true,
      quality: 1.0,
      intensity: 1.0,
      distance: 1.0,
    })
  );
}

fn artefact(section: &str, x: f32, parent_id: u16) -> AlifeObject {
  let mut object: AlifeObject = object(section, lamp(FLAG_R2, 0));

  object.header.section = String::from(section);
  object.header.position = vector(x, 2.0, 5.0);
  object.header.parent_id = parent_id;
  object.clsid = ClsId::Artefact;
  object.inherited = AlifeObjectInherited::CseAlifeItemArtefact(Box::new(AlifeObjectItemArtefact {
    base: AlifeObjectItem {
      base: lamp(FLAG_R2, 0).base,
      condition: 1.0,
      upgrades: Vec::new(),
      update_state: None,
    },
  }));

  object
}

fn pack_objects(objects: &[AlifeObject], sections: Option<&Ltx>) -> Vec<LightDescription> {
  let mut packer: LightsPacker<'_> = LightsPacker::new(None);

  if let Some(sections) = sections {
    packer = packer.with_sections(sections);
  }

  packer.add_objects(objects, &mut |_| None);
  packer.pack()
}

#[test]
fn lights_each_artefact_its_section_lights_at_its_origin_without_its_visual() {
  let ltx: Ltx = sections();
  let lights: Vec<LightDescription> = pack_objects(
    &[
      artefact("af_lit", 10.0, SpawnPacketHeader::NO_PARENT_ID),
      artefact("af_junk", 20.0, SpawnPacketHeader::NO_PARENT_ID),
      artefact("af_unlit", 30.0, SpawnPacketHeader::NO_PARENT_ID),
      artefact("af_missing", 40.0, SpawnPacketHeader::NO_PARENT_ID),
    ],
    Some(&ltx),
  );
  let [lit, junk] = lights.as_slice() else {
    panic!("expected the two lit artefacts, got {lights:?}")
  };

  assert_eq!(lit.kind, LightKind::Point);
  assert_close(&lit.position, vector(10.0, 2.0, -5.0));
  assert_eq!(lit.color, [0.9, 0.4, 0.2]);
  assert_eq!(lit.range, 2.0);
  assert_eq!(lit.range_jitter, 0.0);
  assert_eq!(lit.animator, None);
  assert!(!lit.is_shadowed);
  assert!(matches!(lit.source, LightSource::Artefact { .. }));
  assert_eq!(lit.volumetric, None);
  assert_close(&junk.position, vector(20.0, 2.0, -5.0));
  assert_eq!(junk.color, [0.4, 0.4, 0.4]);
  assert!(junk.is_shadowed);
  // An artefact of rank 1 hides until a detector reveals it; one of rank 0 never hides.
  assert!(lit.source.is_detector_hidden());
  assert!(!junk.source.is_detector_hidden());
}

#[test]
fn lights_an_artefact_at_its_visuals_root_bone() {
  let ltx: Ltx = sections();
  let root: Arc<VisualRestPose> = Arc::new(VisualRestPose {
    names: vec![String::from("link")],
    transforms: vec![VisualTransform {
      i: vector(1.0, 0.0, 0.0),
      j: vector(0.0, 1.0, 0.0),
      k: vector(0.0, 0.0, 1.0),
      c: vector(0.0, 0.25, 0.0),
    }],
  });
  let mut packer: LightsPacker<'_> = LightsPacker::new(None).with_sections(&ltx);

  packer.add_objects(
    &[artefact("af_lit", 10.0, SpawnPacketHeader::NO_PARENT_ID)],
    &mut |_| Some(Arc::clone(&root)),
  );

  let lights: Vec<LightDescription> = packer.pack();

  // The root bone is a quarter of a metre up, which the object's turn about y does not move.
  assert_close(&lights[0].position, vector(10.0, 2.25, -5.0));
}

#[test]
fn lights_no_artefact_whose_section_the_engine_would_refuse() {
  let ltx: Ltx = sections();
  let lights: Vec<LightDescription> = pack_objects(
    &[
      artefact("af_two_fields", 10.0, SpawnPacketHeader::NO_PARENT_ID),
      artefact("af_rangeless", 20.0, SpawnPacketHeader::NO_PARENT_ID),
    ],
    Some(&ltx),
  );

  assert!(lights.is_empty());
}

#[test]
fn lights_no_artefact_held_or_read_without_configs() {
  let ltx: Ltx = sections();
  let held: Vec<LightDescription> = pack_objects(&[artefact("af_lit", 10.0, 3)], Some(&ltx));
  let unconfigured: Vec<LightDescription> =
    pack_objects(&[artefact("af_lit", 10.0, SpawnPacketHeader::NO_PARENT_ID)], None);

  assert!(held.is_empty());
  assert!(unconfigured.is_empty());
}
