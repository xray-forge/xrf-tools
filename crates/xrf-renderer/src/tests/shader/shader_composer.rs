use std::collections::BTreeMap;

use xrf_error::{XrfError, XrfResult};
use xrf_renderer_core::ShaderLines;

use crate::shader::shader_composer::ShaderComposer;

fn compose(modules: &[(&'static str, &'static str)], entry: &str) -> XrfResult<String> {
  let modules: BTreeMap<&str, &'static str> = modules.iter().copied().collect();

  ShaderComposer::compose(entry, &|name: &str| {
    modules
      .get(name)
      .copied()
      .ok_or_else(|| XrfError::new_not_found_error(format!("No shader module '{name}'")))
  })
}

#[test]
fn inlines_each_import_once() {
  let source: String = compose(
    &[
      ("a", "#import \"common\"\n#import \"b\"\nfn a() {}"),
      ("b", "#import \"common\"\nfn b() {}"),
      ("common", "const C: f32 = 1.0;"),
    ],
    "a",
  )
  .unwrap();

  assert_eq!(
    source,
    "// module: common:1\nconst C: f32 = 1.0;\n// module: b:2\nfn b() {}\n// module: a:3\nfn a() {}\n"
  );
}

#[test]
fn gathers_enables_to_the_top_once() {
  let source: String = compose(
    &[
      ("a", "enable x;\n#import \"b\"\nfn a() {}"),
      ("b", "enable x;\nenable y;\nfn b() {}"),
    ],
    "a",
  )
  .unwrap();

  assert_eq!(
    source,
    "enable x;\nenable y;\n// module: b:3\nfn b() {}\n// module: a:3\nfn a() {}\n"
  );
}

#[test]
fn rejects_what_it_cannot_resolve() {
  assert!(compose(&[("a", "#import \"missing\"")], "a").is_err());
  assert!(compose(&[("a", "#if A\nx")], "a").is_err());
}

// A compiler's error names lines of the composed text; each is told back as the module and line it came from.
#[test]
fn tells_a_composed_line_back_as_its_module_and_line() {
  let source: String = compose(
    &[("a", "#import \"b\"\nfn a() {}\nfn broken() {"), ("b", "fn b() {}")],
    "a",
  )
  .unwrap();
  let broken: usize = source.lines().position(|line| line == "fn broken() {").unwrap() + 1;

  assert_eq!(ShaderLines::locate(&source, broken), Some(("a", 3)));
  assert_eq!(
    ShaderLines::annotate(&source, &format!("expected '}}'\n  ┌─ wgsl:{broken}:14")),
    format!("expected '}}'\n  ┌─ wgsl:{broken}:14 (a:3)")
  );

  let place: String = ShaderLines::name_place(u32::try_from(broken).unwrap(), 14);

  assert_eq!(
    ShaderLines::annotate(&source, &format!("{place}: expected '}}'")),
    format!("{place} (a:3): expected '}}'")
  );
}
