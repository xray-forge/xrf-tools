//! The scene objects as the outliner lists them, small enough for one answer, and one object described whole by its id.

use std::sync::Arc;

use serde_json::Value;
use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::{App, Manager};
use xrf_editable_level::{
  EditableLightObject, EditableParticleObject, EditableSceneObject, EditableShape, EditableShapeObject,
  EditableSpawnPointKind, EditableSpawnPointObject,
};
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionScopes, SessionSnapshot};
use xrf_editor_render::plugin::RenderPlugin;
use xrf_ini::IniSection;
use xrf_job::ExecutionRequest;

use crate::commands::scene::describe_scene_object::levels_describe_scene_object;
use crate::commands::scene::describe_scene_objects::levels_describe_scene_objects;
use crate::plugin::LevelsPlugin;
use crate::scene::{
  SceneObjectDescription, SceneObjectId, SceneObjectOutline, SceneObjectsDescription, SceneObjectsOutline,
  SceneObjectsPart, SceneSource, SceneToolKind, SelectedScene, SelectedScenes,
};
use crate::tests::fixtures::{
  open_scene, scene_custom_object, scene_part, silent_server, write_scene, write_scene_part,
};

/// The editor's application with the levels plugin, as the commands find it.
fn application() -> App<MockRuntime> {
  mock_builder()
    .manage(SessionScopes::default())
    .manage(AssetMountState::new())
    .manage(ExecutionState::new(ExecutionRequest::Auto).expect("the pool starts"))
    // The audio plugin manages this before the domain plugins set up.
    .manage(silent_server())
    .plugin(RenderPlugin::init())
    .plugin(LevelsPlugin::init())
    .build(mock_context(noop_assets()))
    .expect("the plugins set up")
}

/// A scene placing a library object, a particle effect, an entity, a light and a restrictor shape.
fn write_placing_scene(resource: &str) -> SceneSource {
  let source: SceneSource = write_scene(resource);

  write_scene_part(
    &source,
    "scene_object.part",
    scene_part(vec![EditableSceneObject {
      object: scene_custom_object("table_0000", 0.0),
      reference: String::from("statics\\table"),
      flags: 0,
    }]),
  );
  write_scene_part(
    &source,
    "ps.part",
    scene_part(vec![EditableParticleObject {
      object: scene_custom_object("exhaust_0000", 0.0),
      reference: String::from("industrial_particles\\exhaust"),
      game_types: EditableParticleObject::ALL_GAME_TYPES,
    }]),
  );
  write_scene_part(
    &source,
    "spawn.part",
    scene_part(vec![EditableSpawnPointObject {
      object: scene_custom_object("lx8_stalker", 1.0),
      kind: EditableSpawnPointKind::Entity {
        section: String::from("stalker"),
        flags: 0,
        data: IniSection::new("spawndata"),
      },
      attached: None,
    }]),
  );
  write_scene_part(
    &source,
    "light.part",
    scene_part(vec![EditableLightObject::new(scene_custom_object("light_0000", 0.0))]),
  );
  write_scene_part(
    &source,
    "shape.part",
    scene_part(vec![EditableShapeObject {
      object: scene_custom_object("shape_0000", 0.0),
      shape: EditableShape::new_unit_box(),
    }]),
  );

  source
}

/// The scene at `source` opened in `application`'s scenes.
fn open(application: &App<MockRuntime>, source: &SceneSource) -> Arc<SessionSnapshot<SelectedScene>> {
  open_scene(
    &application.state::<SelectedScenes>(),
    &application.state::<AssetMountState>(),
    source,
  )
}

fn outline(
  application: &App<MockRuntime>,
  opened: &SessionSnapshot<SelectedScene>,
) -> SessionSnapshot<SceneObjectsOutline> {
  tauri::async_runtime::block_on(levels_describe_scene_objects(
    opened.session_id,
    application.state(),
    application.state(),
    application.state(),
  ))
  .expect("the objects are outlined")
}

fn describe(
  application: &App<MockRuntime>,
  opened: &SessionSnapshot<SelectedScene>,
  id: SceneObjectId,
) -> SessionSnapshot<Option<SceneObjectDescription>> {
  tauri::async_runtime::block_on(levels_describe_scene_object(
    opened.session_id,
    id,
    application.state(),
    application.state(),
    application.state(),
  ))
  .expect("the object is described")
}

fn find_outlined(outline: &SceneObjectsOutline, tool: SceneToolKind) -> &SceneObjectOutline {
  &outline
    .tools
    .iter()
    .find(|outlined| outlined.tool == tool)
    .unwrap_or_else(|| panic!("tool {tool:?} is outlined"))
    .objects[0]
}

#[test]
fn outlines_each_object_by_its_name_group_and_what_it_places_and_nothing_the_inspector_shows() {
  let application: App<MockRuntime> = application();
  let opened: Arc<SessionSnapshot<SelectedScene>> =
    open(&application, &write_placing_scene("scene_objects_outline/placed"));
  let outlined: SessionSnapshot<SceneObjectsOutline> = outline(&application, &opened);

  assert_eq!(outlined.revision, opened.revision);
  assert!(outlined.value.findings.is_empty(), "{:?}", outlined.value.findings);
  assert_eq!(
    [
      SceneToolKind::SceneObject,
      SceneToolKind::Particle,
      SceneToolKind::Spawn,
      SceneToolKind::Light,
      SceneToolKind::Shape,
    ]
    .map(|tool| find_outlined(&outlined.value, tool).placed.as_deref()),
    [
      Some("statics\\table"),
      Some("industrial_particles\\exhaust"),
      Some("stalker"),
      None,
      None,
    ],
    "the library object, the effect and the entity's section searched, nothing for a kind placing none"
  );
  assert_eq!(
    find_outlined(&outlined.value, SceneToolKind::Spawn),
    &SceneObjectOutline {
      name: String::from("lx8_stalker"),
      group: None,
      placed: Some(String::from("stalker")),
    }
  );

  let Value::Object(fields) =
    serde_json::to_value(find_outlined(&outlined.value, SceneToolKind::SceneObject)).expect("the outline serializes")
  else {
    panic!("an object outline is an object");
  };

  let mut keys: Vec<&str> = fields.keys().map(String::as_str).collect();

  keys.sort_unstable();

  assert_eq!(
    keys,
    ["group", "name", "placed"],
    "no index, its place in its tool's objects, and no flags, transform or properties"
  );
}

#[test]
fn describes_one_object_whole_by_its_id_and_none_outside_the_scene() {
  let application: App<MockRuntime> = application();
  let opened: Arc<SessionSnapshot<SelectedScene>> =
    open(&application, &write_placing_scene("scene_objects_outline/one"));
  let id: SceneObjectId = SceneObjectId {
    tool: SceneToolKind::Spawn,
    index: 0,
  };
  let described: SessionSnapshot<Option<SceneObjectDescription>> = describe(&application, &opened, id.clone());
  let objects: Arc<SceneObjectsDescription> = SceneObjectsPart::get(
    &opened,
    &application
      .state::<AssetMountState>()
      .search(&opened.objects_roots)
      .unwrap(),
  );

  assert_eq!(described.revision, opened.revision);
  assert_eq!(
    described.value.as_ref().as_ref(),
    objects.find(&id),
    "the part's description whole"
  );
  assert_eq!(
    described.value.as_ref().as_ref().map(|object| object.name.as_str()),
    Some("lx8_stalker")
  );

  for outside in [
    SceneObjectId {
      tool: SceneToolKind::Spawn,
      index: 1,
    },
    SceneObjectId {
      tool: SceneToolKind::Way,
      index: 0,
    },
  ] {
    assert!(
      describe(&application, &opened, outside.clone()).value.is_none(),
      "{outside:?}"
    );
  }
}
