use serde_json::{Map, Value, json};
use xrf_game_wire::{GameReadDescription, GameRequestKind};

use crate::bridge::game_failure::GameFailure;
use crate::server::mcp_arguments::McpArguments;

/// Tool `game_read`, offering every read the game describes, with `what` naming the read.
///
/// It is built from the description alone, so a new read needs no change here. The bridge checks a call's argument
/// names against the named read; the game validates the values.
pub(crate) struct McpReadTool {
  /// Reads offered, in the game's order.
  reads: Vec<GameReadDescription>,
}

impl McpReadTool {
  /// Tool name.
  pub(crate) const NAME: &'static str = "game_read";

  /// Argument naming the read.
  const WHAT: &'static str = "what";

  /// Description text that holds for every read.
  const ABOUT: &'static str = "Read the running game as JSON without changing it, paused or not. `what` names the \
    read, and the read's arguments go beside it. Unless a read says otherwise, positions are in engine space, and a \
    number's name carries its unit unless it is a count, an id or a ratio. No field is left out: an unknown value is \
    `null`, and an `...Absent` field gives the reason if there is one. An argument of another read or a value past \
    its bound is refused. The reads:";

  /// Creates the tool over `reads`; `None` when there are none.
  pub(crate) fn of(reads: &[GameReadDescription]) -> Option<Self> {
    (!reads.is_empty()).then(|| Self { reads: reads.to_vec() })
  }

  /// Creates the `tools/list` entry: [`Self::ABOUT`] with a line per read, and a schema of `what` and all reads'
  /// arguments.
  pub(crate) fn create_tool(&self) -> Value {
    let mut description: String = String::from(Self::ABOUT);
    let mut properties: Map<String, Value> = Map::new();

    for read in &self.reads {
      description.push_str(&format!("\n- `{}`: {}.", read.name, read.about));

      for (argument, schema) in read.input["properties"].as_object().into_iter().flatten() {
        Self::insert_argument(&mut properties, &read.name, argument, schema);
      }
    }

    properties.insert(
      String::from(Self::WHAT),
      json!({ "type": "string", "enum": self.list_names() }),
    );

    json!({
      "name": Self::NAME,
      "description": description,
      "inputSchema": {
        "type": "object",
        "properties": properties,
        "required": [Self::WHAT],
        "additionalProperties": false
      }
    })
  }

  /// Creates the read request for a call with `arguments`.
  ///
  /// # Errors
  ///
  /// Returns a refusal when `arguments` is no object, `what` names no listed read, or the read does not take an
  /// argument.
  pub(crate) fn create_request(&self, arguments: &Value) -> Result<GameRequestKind, GameFailure> {
    let mut values: Map<String, Value> = arguments
      .as_object()
      .cloned()
      .ok_or_else(|| GameFailure::refused(format!("{}'s arguments must be an object", Self::NAME)))?;
    let what: Option<Value> = values.remove(Self::WHAT);
    let read: &GameReadDescription = self
      .reads
      .iter()
      .find(|read| what.as_ref().is_some_and(|what| *what == read.name))
      .ok_or_else(|| {
        GameFailure::refused(format!(
          "'{}' names the read, one of {}",
          Self::WHAT,
          self.list_names().join(", ")
        ))
      })?;
    let values: Value = Value::Object(values);

    McpArguments::check_names(&format!("{} {}", Self::NAME, read.name), &read.input, &values)?;

    Ok(GameRequestKind::Read {
      name: read.name.clone(),
      values,
    })
  }

  fn list_names(&self) -> Vec<&str> {
    self.reads.iter().map(|read| read.name.as_str()).collect()
  }

  /// Adds an argument of read `read` to `properties`, its description prefixed with the read's name.
  ///
  /// An argument several reads share keeps the first schema and lists each read's description.
  fn insert_argument(properties: &mut Map<String, Value>, read: &str, argument: &str, schema: &Value) {
    let about: String = format!("{read}: {}", schema["description"].as_str().unwrap_or_default());

    match properties.get_mut(argument) {
      Some(shared) => {
        shared["description"] = json!(format!(
          "{}; {about}",
          shared["description"].as_str().unwrap_or_default()
        ));
      }
      None => {
        let mut property: Value = schema.clone();

        property["description"] = Value::from(about);
        properties.insert(String::from(argument), property);
      }
    }
  }
}
