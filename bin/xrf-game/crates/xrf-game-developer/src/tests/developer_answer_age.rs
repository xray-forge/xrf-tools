use std::time::Duration;

use crate::panel::developer_answer_age::DeveloperAnswerAge;

#[test]
fn says_whether_an_answer_came_how_long_ago_or_that_none_will() {
  assert_eq!(
    DeveloperAnswerAge::default().describe(),
    "Waiting for the game's first answer"
  );
  assert_eq!(
    DeveloperAnswerAge::Answered {
      age: Duration::from_millis(1_300)
    }
    .describe(),
    "Answered 1.3 s ago"
  );
  assert_eq!(
    DeveloperAnswerAge::Lost.describe(),
    "No answer: the game's loop stopped"
  );
}
