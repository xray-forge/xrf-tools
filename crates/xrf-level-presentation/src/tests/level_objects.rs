use xray_spawn::{
  AlifeGraphPoint, AlifeLevelChanger, AlifeObject, AlifeObjectAbstract, AlifeObjectDynamicVisual,
  AlifeObjectHangingLamp, AlifeObjectInherited, AlifeObjectItem, AlifeObjectPhysic, AlifeObjectSkeleton,
  AlifeObjectSpaceRestrictor, ClsId, GameVertexId, GraphLevel, Patrol, PatrolLink, PatrolPoint, PhysicsClosingState,
  Shape, SpawnLevelGraph, SpawnLevelGraphPoint,
};
use xrf_collections::HashMap;
use xrf_level_source::fixtures::{new_abstract, new_object};
use xrf_level_source::{LevelSpawn, LevelSpawnRelease};
use xrf_math::{Affine3d, Sphere, Vector3d};
use xrf_renderer_contract::{RenderHelperIcon, RenderHelperShape, RenderLevelHelpers};

use crate::objects::{
  LEVEL_OBJECT_KINDS, LevelObject, LevelObjectDestination, LevelObjectId, LevelObjectKind, LevelObjectKindEntry,
  LevelObjectShape, LevelObjectSources, LevelObjectsDescription, LevelPatrolLink, LevelRestriction,
};

fn new_visual(visual: &str, story_id: u32) -> AlifeObjectDynamicVisual {
  AlifeObjectDynamicVisual {
    base: new_abstract(story_id),
    visual_name: String::from(visual),
    visual_flags: 0,
  }
}

fn new_skeleton() -> AlifeObjectSkeleton {
  AlifeObjectSkeleton {
    name: String::from("$editor"),
    flags: 0,
    source_id: u16::MAX,
  }
}

fn new_physic(visual: &str, story_id: u32) -> AlifeObjectInherited {
  AlifeObjectInherited::CseAlifeObjectPhysic(Box::new(AlifeObjectPhysic {
    base: new_visual(visual, story_id),
    skeleton: new_skeleton(),
    physic_type: 0,
    mass: 10.0,
    fixed_bones: String::new(),
    update_state: PhysicsClosingState::Unset,
  }))
}

fn new_item(visual: &str) -> AlifeObjectInherited {
  AlifeObjectInherited::CseAlifeItem(Box::new(AlifeObjectItem {
    base: new_visual(visual, AlifeObjectAbstract::INVALID_STORY_ID),
    condition: 1.0,
    upgrades: Vec::new(),
    update_state: None,
  }))
}

fn new_lamp(light_flags: u16) -> AlifeObjectInherited {
  AlifeObjectInherited::CseAlifeObjectHangingLamp(Box::new(AlifeObjectHangingLamp {
    base: new_visual("dynamics\\light\\light_lamp", AlifeObjectAbstract::INVALID_STORY_ID),
    skeleton: new_skeleton(),
    main_color: 0,
    main_brightness: 1.0,
    color_animator: String::new(),
    main_range: 8.0,
    light_flags,
    startup_animation: String::new(),
    fixed_bones: String::new(),
    health: 1.0,
    virtual_size: 0.1,
    ambient_radius: 0.0,
    ambient_power: 0.0,
    ambient_texture: String::new(),
    light_texture: String::new(),
    light_bone: String::new(),
    spot_cone_angle: 1.0,
    glow_texture: String::new(),
    glow_radius: 0.0,
    light_ambient_bone: String::new(),
    volumetric_quality: 1.0,
    volumetric_intensity: 1.0,
    volumetric_distance: 1.0,
  }))
}

fn new_graph_point() -> AlifeObjectInherited {
  AlifeObjectInherited::CseAlifeGraphPoint(Box::new(AlifeGraphPoint {
    connection_point_name: String::new(),
    connection_level_name: String::new(),
    location0: 0,
    location1: 0,
    location2: 0,
    location3: 0,
  }))
}

fn new_restrictor(shape: Vec<Shape>, restrictor_type: u8) -> AlifeObjectInherited {
  AlifeObjectInherited::CseAlifeSpaceRestrictor(Box::new(AlifeObjectSpaceRestrictor {
    base: new_abstract(AlifeObjectAbstract::INVALID_STORY_ID),
    shape,
    restrictor_type,
  }))
}

fn new_spawn(objects: Vec<AlifeObject>) -> LevelSpawn {
  LevelSpawn {
    arrivals: Vec::new(),
    objects,
    releases: HashMap::new(),
  }
}

fn describe(objects: Vec<AlifeObject>) -> LevelObjectsDescription {
  LevelObjectsDescription::describe(&LevelObjectSources::of_spawn(&new_spawn(objects)))
}

/// Spawn index, name, kind, visual and story id.
type ListedObject<'a> = (u32, &'a str, LevelObjectKind, Option<u32>, Option<u32>);

fn get_index(object: &LevelObject) -> u32 {
  match object.id {
    LevelObjectId::Spawn { index } => index,
    id => panic!("{id:?} is no spawned object"),
  }
}

fn new_graph() -> SpawnLevelGraph {
  SpawnLevelGraph {
    levels: Vec::new(),
    points: vec![
      SpawnLevelGraphPoint {
        game_vertex_id: GameVertexId(12),
        level_point: Vector3d::new(1.0, 2.0, 3.0),
      },
      SpawnLevelGraphPoint {
        game_vertex_id: GameVertexId(13),
        level_point: Vector3d::new(4.0, 5.0, 6.0),
      },
    ],
    patrols: vec![Patrol {
      name: String::from("zat_walk"),
      points: (0..3)
        .map(|index| PatrolPoint {
          name: format!("wp{index:02}"),
          position: Vector3d::new(index as f32, 0.0, 10.0),
          flags: index,
          level_vertex_id: 100 + index,
          game_vertex_id: GameVertexId(7),
        })
        .collect(),
      links: vec![PatrolLink {
        index: 0,
        links: vec![(1, 0.5), (2, 0.5), (9, 1.0)],
      }],
    }],
  }
}

#[test]
fn lists_every_kind_in_the_order_it_is_declared() {
  for (index, entry) in LEVEL_OBJECT_KINDS.iter().enumerate() {
    assert_eq!(entry.kind as usize, index, "{} stands out of order", entry.label);
    assert_eq!(entry.kind.get_entry(), entry);
  }
}

#[test]
fn reads_each_kind_colour_as_srgb_floats() {
  let entry: &LevelObjectKindEntry = LevelObjectKind::SmartTerrains.get_entry();

  assert_eq!(entry.get_rgb(), [1.0, 152.0 / 255.0, 0.0]);
}

#[test]
fn lists_every_object_in_the_kind_of_its_class_and_names_the_drawn_ones_visuals() {
  let described: LevelObjectsDescription = describe(vec![
    new_object("crate", "physic_object", ClsId::OPhysS, new_physic("physics\\box", 7)),
    new_object("vertex", "graph_point", ClsId::AiGraph, new_graph_point()),
    new_object("medkit", "medkit", ClsId::SFood, new_item("dynamics\\medkit")),
    new_object(
      "lamp",
      "hanging_lamp",
      ClsId::SoHLamp,
      new_lamp(AlifeObjectHangingLamp::FLAG_R2),
    ),
    new_object(
      "fence",
      "space_restrictor",
      ClsId::SpcRsS,
      new_restrictor(Vec::new(), 3),
    ),
  ]);
  let summary: Vec<ListedObject<'_>> = described
    .objects
    .iter()
    .map(|it: &LevelObject| {
      let spawn = it.spawn.as_ref().expect("a spawned object keeps its record");

      (get_index(it), it.name.as_str(), it.kind, spawn.visual, spawn.story_id)
    })
    .collect();

  assert_eq!(
    summary,
    vec![
      (0, "crate", LevelObjectKind::Props, Some(0), Some(7)),
      (2, "medkit", LevelObjectKind::Items, Some(1), None),
      (3, "lamp", LevelObjectKind::Lamps, Some(2), None),
      (4, "fence", LevelObjectKind::Restrictors, None, None),
    ]
  );
  assert_eq!(
    described.visuals,
    vec!["physics\\box", "dynamics\\medkit", "dynamics\\light\\light_lamp"]
  );
}

#[test]
fn names_a_shared_visual_once() {
  let described: LevelObjectsDescription = describe(vec![
    new_object("first", "medkit", ClsId::SFood, new_item("dynamics\\medkit")),
    new_object("second", "medkit", ClsId::SFood, new_item("dynamics\\medkit")),
  ]);

  assert_eq!(described.visuals, vec!["dynamics\\medkit"]);
  assert!(
    described
      .objects
      .iter()
      .all(|it: &LevelObject| it.spawn.as_ref().and_then(|spawn| spawn.visual) == Some(0))
  );
}

// The engine spawns a lamp without the R2 flag on R1 alone.
#[test]
fn passes_over_what_the_level_holds_nothing_of() {
  let described: LevelObjectsDescription = describe(vec![
    new_object("lamp", "hanging_lamp", ClsId::SoHLamp, new_lamp(0)),
    new_object("empty", "physic_object", ClsId::OPhysS, new_physic("", 1)),
  ]);

  assert!(described.objects.is_empty());
  assert!(described.visuals.is_empty());
}

#[test]
fn marks_what_a_new_game_releases_and_why() {
  let described: LevelObjectsDescription =
    LevelObjectsDescription::describe(&LevelObjectSources::of_spawn(&LevelSpawn {
      arrivals: Vec::new(),
      objects: vec![
        new_object("kept", "medkit", ClsId::SFood, new_item("dynamics\\medkit")),
        new_object("removed", "medkit", ClsId::SFood, new_item("dynamics\\medkit")),
        new_object("replaced", "medkit", ClsId::SFood, new_item("dynamics\\medkit")),
      ],
      releases: HashMap::from([
        (1, LevelSpawnRelease::RemoveObjects),
        (2, LevelSpawnRelease::ReplaceItems),
      ]),
    }));
  let releases: Vec<(u32, Option<LevelSpawnRelease>)> = described
    .objects
    .iter()
    .map(|it: &LevelObject| (get_index(it), it.spawn.as_ref().and_then(|spawn| spawn.release)))
    .collect();

  assert_eq!(
    releases,
    vec![
      (0, None),
      (1, Some(LevelSpawnRelease::RemoveObjects)),
      (2, Some(LevelSpawnRelease::ReplaceItems)),
    ]
  );
}

#[test]
fn lists_each_patrol_path_followed_by_its_points_then_the_graph_points() {
  let described: LevelObjectsDescription = LevelObjectsDescription::describe(&LevelObjectSources {
    graph: Some(&new_graph()),
    ..LevelObjectSources::of_spawn(&new_spawn(Vec::new()))
  });
  let listed: Vec<(LevelObjectId, LevelObjectKind, &str, Option<LevelObjectId>)> = described
    .objects
    .iter()
    .map(|it: &LevelObject| (it.id, it.kind, it.name.as_str(), it.parent))
    .collect();
  let path: LevelObjectId = LevelObjectId::Patrol { path: 0 };

  assert_eq!(
    listed,
    vec![
      (path, LevelObjectKind::Patrols, "zat_walk", None),
      (
        LevelObjectId::PatrolPoint { path: 0, point: 0 },
        LevelObjectKind::Patrols,
        "wp00",
        Some(path)
      ),
      (
        LevelObjectId::PatrolPoint { path: 0, point: 1 },
        LevelObjectKind::Patrols,
        "wp01",
        Some(path)
      ),
      (
        LevelObjectId::PatrolPoint { path: 0, point: 2 },
        LevelObjectKind::Patrols,
        "wp02",
        Some(path)
      ),
      (
        LevelObjectId::GraphPoint {
          vertex: GameVertexId(12),
        },
        LevelObjectKind::GraphPoints,
        "vertex 12",
        None
      ),
      (
        LevelObjectId::GraphPoint {
          vertex: GameVertexId(13),
        },
        LevelObjectKind::GraphPoints,
        "vertex 13",
        None
      ),
    ]
  );

  let patrol = described.objects[0]
    .patrol
    .as_ref()
    .expect("the path's points and links");

  assert_eq!(patrol.points[2], Vector3d::new(2.0, 0.0, -10.0));
  assert_eq!(
    patrol.links,
    vec![
      LevelPatrolLink {
        from: 0,
        to: 1,
        weight: 0.5
      },
      LevelPatrolLink {
        from: 0,
        to: 2,
        weight: 0.5
      },
    ]
  );
  assert_eq!(
    described.objects[3].patrol_point.map(|it| (it.flags, it.level_vertex)),
    Some((2, 102))
  );
  assert_eq!(described.objects[4].transform.c, Vector3d::new(1.0, 2.0, -3.0));
}

#[test]
fn hands_the_renderer_each_object_with_a_helper_by_its_place_in_the_listing() {
  let described: LevelObjectsDescription = LevelObjectsDescription::describe(&LevelObjectSources {
    graph: Some(&new_graph()),
    ..LevelObjectSources::of_spawn(&new_spawn(vec![
      new_object("crate", "physic_object", ClsId::OPhysS, new_physic("physics\\box", 7)),
      new_object(
        "fence",
        "space_restrictor",
        ClsId::SpcRsS,
        new_restrictor(Vec::new(), 3),
      ),
    ]))
  });
  let helpers: RenderLevelHelpers = RenderLevelHelpers::from(&described);
  let ids: Vec<u32> = helpers.objects.iter().map(|it| it.id).collect();

  // The fence has no shape, so it has no helper.
  assert_eq!(ids, vec![0, 2, 3, 4, 5, 6, 7]);
  assert_eq!(helpers.objects[0].shapes, vec![RenderHelperShape::Model { object: 0 }]);
  assert_eq!(helpers.objects[0].kind, LevelObjectKind::Props as u32);
  assert!(matches!(
    &helpers.objects[1].shapes[..],
    [RenderHelperShape::Segments { ends }] if ends.len() == 6
  ));
  assert!(matches!(
    helpers.objects[2].shapes[..],
    [RenderHelperShape::Icon {
      icon: RenderHelperIcon::PatrolPoint,
      ..
    }]
  ));
  assert_eq!(helpers.objects[1].kind, LevelObjectKind::Patrols as u32);
}

// Shapes stay relative to the object, mirrored through `z` as its transform is.
#[test]
fn keeps_a_volumes_shapes_in_its_own_renderer_space_and_whom_it_restricts() {
  let described: LevelObjectsDescription = describe(vec![
    new_object(
      "keep_in",
      "space_restrictor",
      ClsId::SpcRsS,
      new_restrictor(
        vec![Shape::Sphere(Sphere {
          center: Vector3d::new(1.0, 2.0, 3.0),
          radius: 4.0,
        })],
        4,
      ),
    ),
    new_object(
      "keep_out",
      "space_restrictor",
      ClsId::SpcRsS,
      new_restrictor(
        vec![Shape::Box(Affine3d {
          x_axis: Vector3d::new(2.0, 0.0, 0.0),
          y_axis: Vector3d::new(0.0, 2.0, 0.0),
          z_axis: Vector3d::new(0.0, 0.0, 2.0),
          translation: Vector3d::new(0.0, 0.0, 5.0),
        })],
        1,
      ),
    ),
  ]);
  let volumes: Vec<(&str, Vec<LevelObjectShape>, LevelRestriction)> = described
    .objects
    .iter()
    .map(|it: &LevelObject| {
      let volume = it.volume.as_ref().expect("a restrictor is a volume");

      (it.name.as_str(), volume.shapes.clone(), volume.restriction)
    })
    .collect();

  assert_eq!(
    volumes,
    vec![
      (
        "keep_in",
        vec![LevelObjectShape::Sphere {
          center: Vector3d::new(1.0, 2.0, -3.0),
          radius: 4.0
        }],
        LevelRestriction::In
      ),
      (
        "keep_out",
        vec![LevelObjectShape::Box {
          axes: [
            Vector3d::new(2.0, 0.0, 0.0),
            Vector3d::new(0.0, 2.0, 0.0),
            Vector3d::new(0.0, 0.0, -2.0)
          ],
          center: Vector3d::new(0.0, 0.0, -5.0),
        }],
        LevelRestriction::Out
      ),
    ]
  );
}

#[test]
fn points_a_level_changer_toward_its_destination_across_the_world() {
  let new_level = |id: u8, name: &str, offset: Vector3d| GraphLevel {
    id,
    name: String::from(name),
    section: String::from(name),
    guid: Default::default(),
    offset,
  };
  let graph: SpawnLevelGraph = SpawnLevelGraph {
    levels: vec![
      new_level(1, "zaton", Vector3d::new(0.0, 0.0, 0.0)),
      new_level(2, "pripyat", Vector3d::new(300.0, 50.0, 400.0)),
      new_level(3, "labx8", Vector3d::new(0.0, 70.0, 0.0)),
    ],
    ..SpawnLevelGraph::default()
  };
  let lead_to = |name: &str, graph: Option<&SpawnLevelGraph>| -> Option<LevelObjectDestination> {
    let changer: AlifeLevelChanger = AlifeLevelChanger {
      base: AlifeObjectSpaceRestrictor {
        base: new_abstract(AlifeObjectAbstract::INVALID_STORY_ID),
        shape: Vec::new(),
        restrictor_type: 3,
      },
      dest_game_vertex_id: GameVertexId(0),
      dest_level_vertex_id: 0,
      dest_position: Vector3d::new(0.0, 0.0, 0.0),
      dest_direction: Vector3d::new(0.0, 0.0, 0.0),
      dest_level_name: String::from(name),
      dest_graph_point: String::new(),
      silent_mode: 0,
      enabled: 1,
      hint: String::new(),
    };
    let spawn: LevelSpawn = new_spawn(vec![new_object(
      "exit",
      "level_changer",
      ClsId::SpcRsS,
      AlifeObjectInherited::SeLevelChanger(Box::new(changer)),
    )]);

    LevelObjectsDescription::describe(&LevelObjectSources {
      level: Some("zaton"),
      graph,
      ..LevelObjectSources::of_spawn(&spawn)
    })
    .objects[0]
      .volume
      .as_ref()
      .and_then(|volume| volume.destination.clone())
  };
  let expect = |level: &str, direction: Option<Vector3d>| {
    Some(LevelObjectDestination {
      level: String::from(level),
      direction,
    })
  };

  assert_eq!(
    lead_to("pripyat", Some(&graph)),
    expect("pripyat", Some(Vector3d::new(0.6, 0.0, -0.8)))
  );
  // Under the level itself, outside the graph, and without one.
  assert_eq!(lead_to("labx8", Some(&graph)), expect("labx8", None));
  assert_eq!(lead_to("jupiter", Some(&graph)), expect("jupiter", None));
  assert_eq!(lead_to("pripyat", None), expect("pripyat", None));
}
