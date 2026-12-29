use xrf_collections::BTreeSet;

use crate::context::gpu_requirements::MAX_BUFFERS_PER_STAGE;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::shader::generated_shader_list::list_generated_shaders;

#[test]
fn every_module_composes_and_validates() {
  let library: ShaderLibrary = ShaderLibrary::default();
  let modules: Vec<&str> = library.list_modules().collect();

  assert!(!modules.is_empty());

  for name in modules {
    let source: String = library
      .compose(name)
      .unwrap_or_else(|error| panic!("'{name}': {error}"));

    validate(name, &source, naga::valid::Capabilities::all());
  }
}

#[test]
fn every_module_composes_without_ray_queries() {
  let library: ShaderLibrary = ShaderLibrary::default();
  let features: wgpu::Features = wgpu::Features::all().difference(wgpu::Features::EXPERIMENTAL_RAY_QUERY);
  let mut fallen_back: usize = 0;

  for name in library.list_modules() {
    let source: String = library
      .compose_for(name, features)
      .unwrap_or_else(|error| panic!("'{name}': {error}"));

    if source != library.compose(name).expect("composes") {
      fallen_back += 1;
      validate(
        name,
        &source,
        naga::valid::Capabilities::all().difference(naga::valid::Capabilities::RAY_QUERY),
      );
    }
  }

  assert!(fallen_back > 0, "No module imports a fallback");
}

#[test]
fn a_reload_stales_only_the_modules_composing_from_a_change() {
  let library: ShaderLibrary = ShaderLibrary::default();
  let quad: Vec<&str> = library.list_dependents(&["common/quad"]);

  assert_eq!(
    quad,
    vec![
      "common/quad",
      "frame/calibration",
      "frame/flare",
      "frame/particles",
      "frame/thunder",
      "static/impostor"
    ]
  );

  let traced: Vec<&str> = library.list_dependents(&["common/scene_trace_none"]);

  assert!(traced.contains(&"common/scene_trace"));
  assert!(traced.contains(&"common/scene_trace_none"));
  assert!(!traced.contains(&"frame/present"));
}

/// A module the passes generate is embedded only once its file is checked in.
#[test]
fn embeds_every_generated_module() {
  let library: ShaderLibrary = ShaderLibrary::default();
  let embedded: BTreeSet<&str> = library.list_modules().collect();

  for (name, _) in list_generated_shaders().expect("the passes sharing a module agree on its bindings") {
    assert!(embedded.contains(name), "'{name}' is generated but not embedded");
  }
}

/// A layout past Metal's buffer limit for a stage must fail on any machine; a Mac without ray queries never builds the
/// traced passes.
#[test]
fn every_module_binds_at_most_the_buffers_a_stage_allows() {
  let library: ShaderLibrary = ShaderLibrary::default();

  for name in library.list_modules() {
    let source: String = library.compose(name).expect("composes");
    let module: naga::Module = naga::front::wgsl::parse_str(&source).expect("parses");
    let buffers: usize = module
      .global_variables
      .iter()
      .filter(|(_, global)| global.binding.is_some())
      .filter(|(_, global)| {
        matches!(
          global.space,
          naga::AddressSpace::Storage { .. } | naga::AddressSpace::Uniform
        ) || matches!(
          module.types[global.ty].inner,
          naga::TypeInner::AccelerationStructure { .. }
        )
      })
      .count();

    assert!(
      buffers <= MAX_BUFFERS_PER_STAGE as usize,
      "'{name}' binds {buffers} buffers and acceleration structures, past the {MAX_BUFFERS_PER_STAGE} a stage"
    );
  }
}

fn validate(name: &str, source: &str, capabilities: naga::valid::Capabilities) {
  let module: naga::Module = naga::front::wgsl::parse_str(source)
    .unwrap_or_else(|error| panic!("'{name}' does not parse:\n{}", error.emit_to_string(source)));

  naga::valid::Validator::new(naga::valid::ValidationFlags::all(), capabilities)
    .validate(&module)
    .unwrap_or_else(|error| panic!("'{name}' does not validate:\n{}", error.emit_to_string(source)));
}
