use std::path::Path;

use crate::tests::words::refused_words::RefusedWords;
use crate::tests::words::worded_file::WordedFile;

const WORDS: RefusedWords = RefusedWords {
  words: &["acme", "hemi"],
  allowed: &["hemispher"],
};

#[test]
fn keeps_the_renderer_free_of_the_words_of_one_game() {
  let crates: &Path = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/.."));

  for name in RefusedWords::RENDERER_CRATES {
    let files: Vec<WordedFile> = WordedFile::list_crate(&crates.join(name));
    let problems: Vec<String> = RefusedWords::RENDERER.list_problems(&files);

    assert!(!files.is_empty(), "crates/{name} has no file to read");
    assert!(
      problems.is_empty(),
      "crates/{name} names a game or its engine. Say what the thing does instead, or keep it in an importer:\n{}",
      problems.join("\n")
    );
  }
}

#[test]
fn refuses_a_word_in_a_path_a_comment_and_an_identifier() {
  assert_eq!(
    WORDS.list_problems(&[
      WordedFile::new("src/acme_sky.rs", "/// As ACME does.\nlet hemi_scale = 1.0;"),
      WordedFile::new("src/sky.rs", "/// Light over the hemisphere.\nlet scale = 1.0;"),
    ]),
    [
      "src/acme_sky.rs is named by \"acme\".",
      "src/acme_sky.rs:1 says \"acme\".",
      "src/acme_sky.rs:2 says \"hemi\".",
    ]
  );
}
