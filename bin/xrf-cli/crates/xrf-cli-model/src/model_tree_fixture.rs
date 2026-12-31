use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use xrf_error::XrfResult;
use xrf_gltf::GltfFormat;
use xrf_image::{PngFile, Rgba, RgbaImage};
use xrf_model_xray_import::fixtures::{BankFixture, PartFixture};
use xrf_testing::GeneratedResources;

use crate::import_xray::model_tree_import::ModelTreeImport;

/// Tree of one imported model that plays one clip set, whose files a test changes as an editor would.
pub(crate) struct ModelTreeFixture {
  pub(crate) root: PathBuf,
}

impl ModelTreeFixture {
  pub(crate) const MODEL: &'static str = "models/walker.glb";
  pub(crate) const CLIPS: &'static str = "models/walk_animation.glb";
  pub(crate) const MODEL_TEXT: &'static str = "definitions/models/walker.ltx";
  pub(crate) const RIG_TEXT: &'static str = "definitions/models/walker.rig.ltx";
  pub(crate) const CLIPS_TEXT: &'static str = "definitions/models/walk_animation.ltx";

  pub(crate) fn create(name: &str) -> XrfResult<Self> {
    let directory: PathBuf = GeneratedResources::create_dir(name)?;
    let meshes: PathBuf = directory.join("xray/meshes");
    let fixture: Self = Self {
      root: directory.join("models"),
    };

    xrf_fs::create_dir_all(&meshes)?;
    xrf_fs::write(
      meshes.join("walk_animation.omf"),
      BankFixture::new(&["walk_0", "walk_1"]).render()?,
    )?;
    xrf_fs::write(
      meshes.join("walker.ogf"),
      PartFixture::render_model_playing(&[PartFixture::new("wpn\\gun", "models\\model")], &["walk_animation"])?,
    )?;
    ModelTreeImport {
      destination: &fixture.root,
      roots: &[],
      format: GltfFormat::Binary,
      is_forced: false,
    }
    .import(&directory.join("xray"))?;
    xrf_fs::create_dir_all(fixture.root.join("textures/wpn"))?;
    Self::write_picture(&fixture.root.join("textures/wpn/gun.png"), [200, 100, 50, 255])?;

    Ok(fixture)
  }

  /// Writes a small picture of one colour as a PNG.
  pub(crate) fn write_picture(path: &Path, colour: [u8; 4]) -> XrfResult {
    PngFile::encode(&RgbaImage::from_pixel(4, 4, Rgba(colour)))?.write_to_path(path)
  }

  /// Puts the bytes of a picture into the model as the colour of its first material, as an export does.
  pub(crate) fn embed(&self, picture: &[u8]) -> XrfResult {
    self.edit(Self::MODEL, |document, buffer| {
      let views: &mut Vec<Value> = document["bufferViews"].as_array_mut().expect("Expect views");
      let view: usize = views.len();

      buffer.resize(buffer.len().next_multiple_of(4), 0);
      views.push(json!({ "buffer": 0, "byteOffset": buffer.len(), "byteLength": picture.len() }));
      buffer.extend(picture);
      document["images"] = json!([{ "bufferView": view, "mimeType": "image/png", "name": "gun" }]);
      document["textures"] = json!([{ "source": 0 }]);
      document["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({ "index": 0 });
    })
  }

  /// Changes the document of a `.glb`, and its buffer.
  pub(crate) fn edit(&self, file: &str, change: impl FnOnce(&mut Value, &mut Vec<u8>)) -> XrfResult {
    let path: PathBuf = self.root.join(file);
    let glb: Vec<u8> = xrf_fs::read_file(&path, "Model was not read")?;
    let (mut document, mut buffer) = Self::split(&glb);

    change(&mut document, &mut buffer);
    document["buffers"][0]["byteLength"] = Value::from(buffer.len());

    let mut json: Vec<u8> = document.to_string().into_bytes();

    json.resize(json.len().next_multiple_of(4), b' ');
    buffer.resize(buffer.len().next_multiple_of(4), 0);

    let mut edited: Vec<u8> = Vec::from(*b"glTF");

    edited.extend(2u32.to_le_bytes());
    edited.extend((28 + json.len() as u32 + buffer.len() as u32).to_le_bytes());
    edited.extend((json.len() as u32).to_le_bytes());
    edited.extend(b"JSON");
    edited.extend(json);
    edited.extend((buffer.len() as u32).to_le_bytes());
    edited.extend(b"BIN\0");
    edited.extend(buffer);
    xrf_fs::write(path, edited)?;

    Ok(())
  }

  /// Writes the model as a text with its arrays beside it instead, and returns the path of the text.
  pub(crate) fn split_model(&self, change: impl FnOnce(&mut Value)) -> XrfResult<PathBuf> {
    let binary: PathBuf = self.root.join(Self::MODEL);
    let text: PathBuf = binary.with_extension("gltf");
    let (mut document, buffer) = Self::split(&xrf_fs::read_file(&binary, "Model was not read")?);

    document["buffers"][0]["uri"] = Value::from("walker.bin");
    change(&mut document);
    xrf_fs::write(&text, document.to_string())?;
    xrf_fs::write(binary.with_extension("bin"), buffer)?;
    xrf_fs::remove_file(&binary)?;
    self.edit_text(Self::MODEL_TEXT, "walker.glb", "walker.gltf")?;

    Ok(text)
  }

  /// Replaces one text of a definition file.
  pub(crate) fn edit_text(&self, file: &str, from: &str, to: &str) -> XrfResult {
    let path: PathBuf = self.root.join(file);
    let text: String = xrf_fs::read_to_string(&path)?;

    assert!(text.contains(from), "Expect {from} in {text}");
    xrf_fs::write(path, text.replacen(from, to, 1))?;

    Ok(())
  }

  /// Splits a `.glb` into its document and its buffer.
  pub(crate) fn split(glb: &[u8]) -> (Value, Vec<u8>) {
    let length: usize = u32::from_le_bytes([glb[12], glb[13], glb[14], glb[15]]) as usize;

    (
      serde_json::from_slice(&glb[20..20 + length]).expect("Expect a glTF document"),
      glb[28 + length..].to_vec(),
    )
  }

  /// Finds a node of a document by the start of its name.
  pub(crate) fn find_node<'a>(document: &'a mut Value, name: &str) -> &'a mut Value {
    document["nodes"]
      .as_array_mut()
      .into_iter()
      .flatten()
      .find(|it| it["name"].as_str().is_some_and(|it| it.starts_with(name)))
      .expect("Expect the node")
  }
}
