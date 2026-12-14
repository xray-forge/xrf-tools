use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct CargoDependency {
  pub(crate) name: String,
  /// `dev` or `build`; `None` for a normal dependency.
  pub(crate) kind: Option<String>,
  /// The platform of a `[target.'<platform>'.*]` table.
  target: Option<String>,
}

impl CargoDependency {
  /// The manifest table declaring the dependency, as the manifest writes it.
  pub(crate) fn table(&self) -> String {
    let table: &str = match self.kind.as_deref() {
      Some("dev") => "dev-dependencies",
      Some("build") => "build-dependencies",
      _ => "dependencies",
    };

    match &self.target {
      Some(target) => format!("[target.'{target}'.{table}]"),
      None => format!("[{table}]"),
    }
  }
}
