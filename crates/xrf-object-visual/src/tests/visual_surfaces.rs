use xray_object_rawdata::ObjectCompileOptions;
use xray_shaders::ShaderBlenderClass;
use xray_shaders::fixtures::ShaderBlenderFixture;
use xrf_material::{XraySurfaceDeclaration, XraySurfaceDescriptor, XraySurfaceDraw, XrayTextureScope};
use xrf_material_xray_import::XraySurfaceResolver;
use xrf_material_xray_import::fixtures::FixtureTree;
use xrf_vfs::{XrayLookupScope, XrayMountId, XraySearch, XrayVfs};

use crate::object_visual::ObjectVisual;
use crate::tests::fixtures::{compile_source, object_of, quad, surface};

fn mount_search(tree: &FixtureTree) -> XraySearch {
  let mut vfs: XrayVfs = XrayVfs::new();
  let id: XrayMountId = vfs.mount_directory("", tree.root()).expect("the tree mounts");

  XraySearch::new(vfs).with_search_path("tree", XrayLookupScope::only([id]))
}

#[test]
fn answers_each_submesh_in_its_order_by_the_shader_it_declares() {
  let tree: FixtureTree = FixtureTree::new("object_visual_surfaces")
    .with_shader_library(&[ShaderBlenderFixture::of(ShaderBlenderClass::DEFAULT, "models\\model")]);
  let visual: ObjectVisual = ObjectVisual::compile(
    &object_of(&[
      surface("models\\model", "wood\\planks", &quad(1.0, 1.0)),
      surface("models\\missing", "wood\\nails", &quad(1.0, 1.0)),
    ]),
    &compile_source(),
    &ObjectCompileOptions::default(),
  )
  .expect("the object compiles");
  let resolver: XraySurfaceResolver = XraySurfaceResolver::open(&mount_search(&tree), XrayTextureScope::shared());
  let surfaces: Vec<XraySurfaceDescriptor> = visual
    .package
    .description
    .submeshes
    .iter()
    .map(|submesh| resolver.describe_submesh(submesh.shader_name.as_deref(), submesh.texture_name.as_deref()))
    .collect();

  assert_eq!(
    surfaces.len(),
    visual.package.description.submeshes.len(),
    "one answer a submesh"
  );
  assert_eq!(surfaces[0].draw, XraySurfaceDraw::Opaque);
  assert_eq!(surfaces[0].textures, ["wood\\planks"], "the one texture it names");
  assert_ne!(surfaces[0].declaration, XraySurfaceDeclaration::Undefined);
  assert_eq!(
    surfaces[1].declaration,
    XraySurfaceDeclaration::Undefined,
    "a shader the library lacks is named so rather than left out"
  );
}
