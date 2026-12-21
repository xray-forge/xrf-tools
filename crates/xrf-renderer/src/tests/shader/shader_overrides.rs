use std::path::PathBuf;

use xrf_collections::BTreeMap;
use xrf_testing::GeneratedResources;

use crate::shader::embedded_shaders::EmbeddedShaders;
use crate::shader::shader_library::ShaderLibrary;

/// A `common/quad` override marked so a composed module shows whether it took it.
const QUAD: &str = "// overridden quad\n";

fn overrides(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
  entries
    .iter()
    .map(|(name, source)| (name.to_string(), source.to_string()))
    .collect()
}

#[test]
fn composes_an_override_into_its_importers_and_leaves_it_out_of_the_shipped_source() {
  let library: ShaderLibrary = ShaderLibrary::default().with_overrides(overrides(&[("common/quad", QUAD)]));
  let features: wgpu::Features = wgpu::Features::all();

  assert!(library.compose("frame/flare").expect("composes").contains(QUAD));
  assert!(
    !library
      .compose_shipped_for("frame/flare", features)
      .expect("composes")
      .contains(QUAD)
  );
  assert_eq!(library.list_overrides_for("frame/flare", features), ["common/quad"]);
  assert!(library.list_overrides_for("frame/present", features).is_empty());
}

#[test]
fn answers_the_modules_whose_overrides_changed_and_leaves_out_a_name_of_no_module() {
  let mut library: ShaderLibrary = ShaderLibrary::default();

  assert_eq!(
    library.set_overrides(overrides(&[("common/quad", QUAD), ("common/nothing", QUAD)])),
    ["common/quad"]
  );
  assert!(
    library.set_overrides(overrides(&[("common/quad", QUAD)])).is_empty(),
    "the same overrides change nothing"
  );
  assert_eq!(library.set_overrides(BTreeMap::new()), ["common/quad"]);

  let (name, embedded): (&str, &str) = EmbeddedShaders::list()[0];

  assert!(
    library
      .set_overrides(overrides(&[(name, &embedded.replace('\n', "\r\n"))]))
      .is_empty(),
    "a shipped source, whatever its line endings, overrides nothing"
  );
  assert!(!library.compose("frame/flare").expect("composes").contains(QUAD));
}

#[test]
fn exports_every_embedded_module_as_its_file() {
  let directory: PathBuf = GeneratedResources::create_dir(&GeneratedResources::sample_name(file!(), "exported"))
    .expect("the export directory is made");
  let count: usize = EmbeddedShaders::export(&directory).expect("the modules are written");

  assert_eq!(count, EmbeddedShaders::list().len());

  for (name, source) in EmbeddedShaders::list() {
    assert_eq!(
      xrf_fs::read_to_string(EmbeddedShaders::get_file(&directory, name)).expect("the file reads"),
      *source,
      "{name}"
    );
  }
}
