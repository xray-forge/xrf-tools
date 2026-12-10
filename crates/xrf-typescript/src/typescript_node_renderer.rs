use swc_common::SourceMap;
use swc_common::sync::Lrc;
use swc_ecma_codegen::text_writer::JsWriter;
use swc_ecma_codegen::{Config, Emitter, Node};
use xrf_error::{XrfError, XrfResult};

/// Renders a node of a parsed source, an item, a type or an expression, as canonical TypeScript through SWC's emitter.
pub struct TypeScriptNodeRenderer;

impl TypeScriptNodeRenderer {
  /// Render `node` as canonical TypeScript, carrying neither comments nor layout.
  ///
  /// SWC keeps comments outside the tree, so a parsed node holds none, and the minifying emitter writes one
  /// deterministic spelling. That is what lets two differently formatted copies of a declaration compare equal, which
  /// comparing source text cannot do.
  ///
  /// # Errors
  ///
  /// When the emitter cannot write the node.
  pub fn render(node: &impl Node, source_map: &Lrc<SourceMap>) -> XrfResult<String> {
    let mut buffer: Vec<u8> = Vec::new();
    let mut emitter = Emitter {
      cfg: Config::default().with_minify(true),
      cm: Lrc::clone(source_map),
      comments: None,
      wr: JsWriter::new(Lrc::clone(source_map), "\n", &mut buffer, None),
    };

    node
      .emit_with(&mut emitter)
      .map_err(|error| XrfError::invalid(format!("Failed to render a TypeScript node: {error}")))?;

    String::from_utf8(buffer)
      .map_err(|error| XrfError::invalid(format!("Rendered TypeScript is not valid UTF-8: {error}")))
  }
}
