use std::path::PathBuf;
use std::sync::Arc;

use image::RgbaImage;
use xrf_error::XrfResult;
use xrf_item::ItemCells;
use xrf_job::ExecutionRequest;
use xrf_math::{Aabb, Sphere, Vector3d};
use xrf_ogf::{
  OgfFile, OgfGeometry, OgfHeaderChunk, OgfTextureChunk, OgfVertex, OgfVertexData, OgfVertexLink, OgfVertexLinks,
};
use xrf_renderer_contract::RenderWorkers;
use xrf_renderer_host::RendererLibraries;
use xrf_testing::{GeneratedResources, GpuRequirement};
use xrf_vfs::{XrayMountMode, XrayRoots, XraySearch, XrayVfsHost};

use crate::renderer::IconRenderer;
use crate::scene::{IconModel, SceneModel};
use crate::settings::{IconPreset, IconSettings, IconView};

/// A square standing across the viewer's way, `size` metres a side, its texture missing.
fn board(size: f32) -> OgfFile {
  let vertex = |x: f32, y: f32| OgfVertex {
    position: Vector3d { x, y, z: 0.0 },
    normal: Vector3d { x: 0.0, y: 0.0, z: 1.0 },
    tangent: Vector3d { x: 1.0, y: 0.0, z: 0.0 },
    binormal: Vector3d { x: 0.0, y: 1.0, z: 0.0 },
    texture_u: x / size,
    texture_v: y / size,
    links: OgfVertexLinks::from([OgfVertexLink { bone: 0, weight: 1.0 }]),
  };
  let vertices: Vec<OgfVertex> = vec![
    vertex(0.0, 0.0),
    vertex(size, 0.0),
    vertex(size, size),
    vertex(0.0, size),
  ];

  OgfFile {
    header: OgfHeaderChunk {
      version: 4,
      model_type: 5,
      shader_id: 0,
      bounding_box: Aabb {
        min: Vector3d { x: 0.0, y: 0.0, z: 0.0 },
        max: Vector3d {
          x: size,
          y: size,
          z: 0.0,
        },
      },
      bounding_sphere: Sphere {
        center: Vector3d {
          x: size / 2.0,
          y: size / 2.0,
          z: 0.0,
        },
        radius: size,
      },
    },
    texture: Some(OgfTextureChunk {
      texture_name: String::from("test\\board"),
      shader_name: String::from("models\\model"),
      trailing: Vec::new(),
    }),
    geometry: Some(OgfGeometry {
      vertex_count: Some(vertices.len() as u32),
      // Both sides, so it shows whichever way the viewer stands.
      indices: Some(vec![0, 1, 2, 0, 2, 3, 2, 1, 0, 3, 2, 0]),
      skin_bone_indices: vec![0],
      vertex_format: Some(0x1207_1980),
      vertices: Some(OgfVertexData::Skinned(vertices)),
    }),
    description: None,
    geometry_container: None,
    fastpath: None,
    swi_data: None,
    swi_container: None,
    children: None,
    children_links: None,
    tree_definition: None,
    lod_definition: None,
    bones: None,
    kinematics: None,
    ik_data: None,
    user_data: None,
    lods: None,
    motions: None,
    collision_vertices: None,
    collision_indices: None,
    residue: None,
  }
}

// The first icon is asked of a renderer that has drawn nothing yet, and each after it before the model is shown.
#[test]
fn draws_models_one_after_another_with_no_window() {
  let directory: PathBuf = GeneratedResources::create_dir("icon-renderer/empty-tree").expect("the directory is made");
  let roots: XrayRoots = XrayRoots::from_paths([directory], XrayMountMode::ContainingInstallation);
  let vfs: Arc<XrayVfsHost> = Arc::new(XrayVfsHost::default());
  let search: XraySearch = vfs.search(&roots).expect("the directory opens");
  let renderer: IconRenderer = IconRenderer::new(
    Arc::clone(&vfs),
    RenderWorkers::new(Arc::new(
      ExecutionRequest::Auto.resolve().build_pool().expect("the pool starts"),
    )),
    Arc::new(RendererLibraries::new(None)),
  );
  let settings: IconSettings = IconSettings {
    view: IconView {
      yaw: 0.0,
      pitch: 0.0,
      ..IconView::default()
    },
    look: IconPreset::Neutral.get_look(),
    density: 50,
  };
  let draw = |size: f32| -> XrfResult<RgbaImage> {
    let scene: SceneModel = SceneModel::of_file("board", &board(size), &search, &roots);

    renderer.render(
      &IconModel::new(Arc::new(scene), |_| false)?,
      &settings,
      ItemCells { columns: 2, rows: 1 },
    )
  };
  let first: RgbaImage = match draw(1.0) {
    Ok(icon) => icon,
    Err(error) => return GpuRequirement::skip_without_device(format_args!("no icon drawn: {error}")),
  };

  assert_eq!(first.dimensions(), (100, 50));
  assert_eq!(first.get_pixel(50, 25)[3], 255, "the board stands in the middle");
  assert_eq!(first.get_pixel(2, 25)[3], 0, "and nothing beside it");

  // Framed alike whatever its size, so the same board drawn twice as large is the same picture.
  let second: RgbaImage = draw(2.0).expect("a second model");

  assert_eq!(second.dimensions(), first.dimensions());
  assert_eq!(second.get_pixel(50, 25)[3], 255);
  assert_eq!(draw(1.0).expect("the first again"), first);
}
