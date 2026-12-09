//! What resolving a shader source's includes costs, over a tree made here and held in memory.
//!
//! The tree is shaped like `shaders\r3`: 60 programs, each including `common.h`, which includes five shared headers,
//! two of which include a third. Every include resolves through the DirectX 11 rules, the renderer folder first.

use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::Duration;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_shaders::{ShaderRenderer, XrayShader, XrayShaderSourceLoader};

/// Programs the tree holds.
const PROGRAMS: usize = 60;

/// Lines of shader code each file carries beside its includes.
const BODY_LINES: usize = 120;

struct MemoryLoader {
  sources: HashMap<PathBuf, Vec<u8>>,
}

impl XrayShaderSourceLoader for MemoryLoader {
  fn load_source(&self, path: &Path) -> XrfResult<Option<Vec<u8>>> {
    Ok(self.sources.get(path).cloned())
  }
}

/// A file of `includes` and a body of code lines.
fn source(includes: &[&str]) -> Vec<u8> {
  let mut text: String = includes
    .iter()
    .map(|include| format!("#include \"{include}\"\n"))
    .collect();

  for line in 0..BODY_LINES {
    text.push_str(&format!(
      "float4 value_{line} = tex2D(s_base, I.tc0 * {line}.0) * 0.5; // a comment\n"
    ));
  }

  text.into_bytes()
}

fn tree(root: &Path) -> MemoryLoader {
  let r3: PathBuf = root.join(ShaderRenderer::DirectX11.directory_name());
  let mut sources: HashMap<PathBuf, Vec<u8>> = HashMap::default();

  sources.insert(
    r3.join("common.h"),
    source(&["shared_a.h", "shared_b.h", "shared_c.h", "shared_d.h", "shared_e.h"]),
  );
  sources.insert(r3.join("shared_a.h"), source(&["shared_base.h"]));
  sources.insert(r3.join("shared_b.h"), source(&["shared_base.h"]));

  for header in ["shared_c.h", "shared_d.h", "shared_e.h", "shared_base.h"] {
    sources.insert(r3.join(header), source(&[]));
  }

  for program in 0..PROGRAMS {
    sources.insert(r3.join(format!("program_{program}.ps")), source(&["common.h"]));
  }

  MemoryLoader { sources }
}

fn bench_source(criterion: &mut Criterion) {
  let root: PathBuf = PathBuf::from("shaders");
  let loader: MemoryLoader = tree(&root);
  let programs: Vec<PathBuf> = (0..PROGRAMS)
    .map(|program| root.join("r3").join(format!("program_{program}.ps")))
    .collect();
  let shader: XrayShader =
    XrayShader::load(&programs[0], ShaderRenderer::DirectX11, &root, &loader).expect("a resolving shader");

  assert_eq!(shader.imports().len(), 1, "the program includes common.h");
  assert_eq!(
    shader.imports()[0].shader().imports().len(),
    5,
    "common.h includes five headers"
  );

  let mut group = criterion.benchmark_group("source");

  group.throughput(Throughput::Elements(PROGRAMS as u64));
  group.bench_function("load", |bencher| {
    bencher.iter(|| {
      programs
        .iter()
        .map(|program| {
          XrayShader::load(black_box(program), ShaderRenderer::DirectX11, &root, &loader)
            .expect("a resolving shader")
            .imports()
            .len()
        })
        .sum::<usize>()
    });
  });
  group.finish();
}

fn configure() -> Criterion {
  Criterion::default()
    .warm_up_time(Duration::from_secs(1))
    .measurement_time(Duration::from_secs(3))
}

criterion_group! {
  name = benches;
  config = configure();
  targets = bench_source
}
criterion_main!(benches);
