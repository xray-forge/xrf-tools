use serde_json::{Value, json};

/// Successful tool answer: its text and, for a command with a typed answer, its structured content.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct McpToolResult {
  /// Text content.
  pub text: String,
  /// Structured content by the tool's output schema; `None` for a tool without one.
  pub structured: Option<Value>,
}

impl McpToolResult {
  /// Creates the `tools/call` result.
  pub(crate) fn create_result(&self) -> Value {
    let mut result: Value = json!({ "content": [{ "type": "text", "text": self.text }], "isError": false });

    if let Some(structured) = &self.structured {
      result["structuredContent"] = structured.clone();
    }

    result
  }
}

impl From<String> for McpToolResult {
  fn from(text: String) -> Self {
    Self { text, structured: None }
  }
}
