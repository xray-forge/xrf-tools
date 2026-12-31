use xrf_error::XrfResult;
use xrf_gltf::GltfFile;
use xrf_model_definition::MaterialRemap;
use xrf_vfs::XrayLogicalPath;

use crate::fixtures::{GltfImageFixture, GltfPartFixture};
use crate::tests::model_file::create_file;
use crate::{GltfModelImport, GltfModelSource, ModelImageReference};

#[test]
fn reads_back_a_reference_that_it_writes() -> XrfResult {
  for (file, index, expected) in [
    ("models/box/plank.glb", Some(12), "models\\box\\plank.glb#image12"),
    ("models/box/plank.png", None, "models\\box\\plank.png#image"),
  ] {
    let reference: ModelImageReference = ModelImageReference {
      file: XrayLogicalPath::new(file)?,
      index,
    };

    assert_eq!(reference.to_string(), expected);
    assert_eq!(ModelImageReference::parse(expected), Some(reference));
  }

  // References to textures of the game data, whose companions have a `#` too.
  for texture in [
    "wood\\wood_planks",
    "wood\\wood_bump#",
    "wood\\wood#image0",
    "plank.glb#image",
    "plank.glb#image-1",
  ] {
    assert_eq!(ModelImageReference::parse(texture), None, "{texture}");
  }

  Ok(())
}

#[test]
fn tells_a_picture_beside_a_model_from_a_texture_of_the_game_data() -> XrfResult {
  let model: XrayLogicalPath = XrayLogicalPath::new("models/box/plank.gltf")?;
  let locate = |path: &str| GltfModelSource::locate_own_image(&model, path).map(|it| it.as_str().to_owned());

  assert_eq!(locate("Plank.png").as_deref(), Some("models\\box\\plank.png"));
  assert_eq!(locate("../shared/./a.png").as_deref(), Some("models\\shared\\a.png"));
  assert_eq!(
    locate("../../textures_old/a.png").as_deref(),
    Some("textures_old\\a.png")
  );
  assert_eq!(locate("../../textures/wood/a.dds"), None);
  assert_eq!(locate("../../../a.png"), None);

  Ok(())
}

#[test]
fn takes_the_texture_coordinates_that_the_picture_lies_on() -> XrfResult {
  let file: GltfFile = create_file(|builder| {
    GltfPartFixture {
      image: Some(GltfImageFixture::Named("plank.png")),
      uv_set: 1,
      ..GltfPartFixture::default()
    }
    .push_into(builder)
  })?;

  assert_eq!(
    GltfModelImport::new(&file)?.read_parts()?[0].mesh.uvs,
    GltfPartFixture::UVS
  );

  Ok(())
}

#[test]
fn keeps_the_image_of_a_part_that_is_drawn_with_its_own_material() -> XrfResult {
  let file: GltfFile = create_file(|builder| {
    GltfPartFixture {
      material: "wood\\planks\\models.model.001",
      image: Some(GltfImageFixture::Named("plank.png")),
      ..GltfPartFixture::default()
    }
    .push_into(builder)
  })?;
  let remaps: [MaterialRemap; 1] = [MaterialRemap {
    from: String::from("wood\\planks\\models.model"),
    to: String::from("wood\\moss\\models.model"),
  }];
  let read = |remaps: &[MaterialRemap]| -> XrfResult<Option<usize>> {
    Ok(
      GltfModelImport::new(&file)?
        .with_material_remaps(remaps)
        .read_parts()?
        .remove(0)
        .base_color_image,
    )
  };

  assert_eq!(read(&[])?, Some(0));
  assert_eq!(read(&remaps)?, None);

  Ok(())
}
