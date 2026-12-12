use std::time::Duration;

use crate::panel::devtools_answer_age::DevtoolsAnswerAge;

#[test]
fn says_whether_an_answer_came_how_long_ago_or_that_none_will() {
  assert_eq!(
    DevtoolsAnswerAge::default().describe(),
    "Waiting for the game's first answer"
  );
  assert_eq!(
    DevtoolsAnswerAge::Answered {
      age: Duration::from_millis(1_300)
    }
    .describe(),
    "Answered 1.3 s ago"
  );
  assert_eq!(DevtoolsAnswerAge::Lost.describe(), "No answer: the game's loop stopped");
}
