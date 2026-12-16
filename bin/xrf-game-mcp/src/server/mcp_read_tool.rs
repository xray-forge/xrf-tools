use serde_json::{Map, Value, json};
use xrf_game_wire::{GameReadDescription, GameRequestKind};

use crate::bridge::game_failure::GameFailure;
use crate::server::mcp_arguments::McpArguments;

/// The one tool the bridge offers every read a game describes through: `what` names the read, the reads' arguments
/// stand beside it. It is written from the description alone, so a read the game adds needs no change here. A call is
/// held to the arguments the read named takes; their values are the game's to judge.
pub(crate) struct McpReadTool {
  /// The reads offered, in the game's order.
  reads: Vec<GameReadDescription>,
}

impl McpReadTool {
  /// The tool's name.
  pub(crate) const NAME: &'static str = "game_read";

  /// The argument naming the read.
  const WHAT: &'static str = "what";

  /// What holds for every read, before what the game says of each.
  const ABOUT: &'static str = "Read the running game as JSON, changing nothing, paused or not: the read `what` names, \
    its arguments beside it. Unless the read says otherwise, positions are in engine space, a number's name carries \
    its unit unless it is a count, an id or a ratio, and no field is left out: a value not known is `null`, an \
    `...Absent` field saying why where there is a reason. An argument of another read, or a value past its bound, is \
    refused. The reads:";

  /// The tool offering `reads`; none where there is none to offer.
  pub(crate) fn of(reads: &[GameReadDescription]) -> Option<Self> {
    (!reads.is_empty()).then(|| Self { reads: reads.to_vec() })
  }

  /// Creates the tool as `tools/list` answers it: its description [`Self::ABOUT`] and a line for each read, its
  /// schema `what` and each argument any read takes.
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

  /// Creates the request a call with `arguments` makes of the game: the read `what` names, with the rest as its
  /// values.
  ///
  /// # Errors
  ///
  /// Refuses arguments that are no object, a `what` that names no read listed, and an argument the read named does not
  /// take, naming those it does.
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

  /// Adds to `properties` the `argument` of read `read`, as `schema` states it, its description led by the read's
  /// name; one another read named already keeps its schema, alike in both, and is described for each.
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
