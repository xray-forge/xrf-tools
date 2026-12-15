use serde_json::{Value, json};

use crate::command::command_declaration::CommandDeclaration;
use crate::command::values::command_values::CommandValues;
use crate::tests::command::fixtures::{Draw, WeatherSet};

/// The weather cycles a host supplies by the list's name, none for any other list.
fn list_cycles(list: &str) -> Option<Vec<String>> {
  (list == "weather_cycles").then(|| vec![String::from("clear"), String::from("Rain")])
}

/// The values `words` read as after `weather set`, held to the cycles `supplied` gives, in any case where
/// `is_any_case`.
fn read_cycle(words: &str, supplied: &dyn Fn(&str) -> Option<Vec<String>>, is_any_case: bool) -> Result<Value, String> {
  CommandValues::read_words(&WeatherSet::signature(), words)
    .and_then(|values| values.hold_supplied(&WeatherSet::signature(), supplied, is_any_case))
    .map(|values| values.to_value())
    .map_err(|refusal| refusal.to_string())
}

#[test]
fn reads_a_choice_from_words_in_any_case_and_from_json_exactly() {
  for words in ["squads on", "SQUADS on", "Squads ON"] {
    assert_eq!(
      CommandValues::read_words(&Draw::signature(), words).map(|values| values.to_value()),
      Ok(json!({ "kind": "squads", "switch": true })),
      "{words}"
    );
  }

  assert_eq!(
    CommandValues::read_json(&Draw::signature(), &json!({ "kind": "SQUADS" })).map_err(|refusal| refusal.to_string()),
    Err(String::from(
      "'SQUADS' is no kind: one of squads, smarts, switch, graph, volumes, ladders"
    )),
    "JSON names a choice exactly"
  );
}

#[test]
fn holds_a_supplied_word_to_its_hosts_list_in_any_case_spelled_as_the_list_spells_it() {
  assert_eq!(
    read_cycle("RAIN cut", &list_cycles, true),
    Ok(json!({ "cycle": "Rain", "cut": true }))
  );
  assert_eq!(
    read_cycle("Clear", &list_cycles, true),
    Ok(json!({ "cycle": "clear", "cut": false }))
  );
  assert_eq!(
    read_cycle("fog", &list_cycles, true),
    Err(String::from("'fog' is no cycle: one of clear, Rain"))
  );
  assert_eq!(
    read_cycle("rain", &list_cycles, false),
    Err(String::from("'rain' is no cycle: one of clear, Rain")),
    "JSON names a supplied value exactly"
  );
  assert_eq!(
    read_cycle("fog", &|_: &str| None, true),
    Ok(json!({ "cycle": "fog", "cut": false })),
    "a list the host gives none of now leaves the word for the command to check"
  );
  assert_eq!(
    read_cycle("fog", &|_: &str| Some(Vec::new()), true),
    Err(String::from("'fog' is no cycle: none is listed now"))
  );
}
