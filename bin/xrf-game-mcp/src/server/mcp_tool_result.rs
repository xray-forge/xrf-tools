use serde_json::{Value, json};

/// What a tool answers when it succeeds: its text, and for an exposed command answering a typed value that value, its
/// structured content by the output schema its tool lists.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct McpToolResult {
  /// The text content.
  pub text: String,
  /// The structured content; none for a tool listing no output schema.
  pub structured: Option<Value>,
}

impl McpToolResult {
  /// The tool call's result: its text as text content, its structured content beside it where it has one.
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
