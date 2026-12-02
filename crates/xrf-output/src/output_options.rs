use std::fmt::Display;
use std::sync::Arc;

use crate::output_kind::OutputKind;
use crate::output_record::OutputRecord;
use crate::output_verbosity::OutputVerbosity;
use crate::sink::{NoopOutput, Output};

/// Runtime output configuration for a workflow.
#[derive(Clone)]
pub struct OutputOptions {
  output: Arc<dyn Output>,
  verbosity: OutputVerbosity,
}

impl OutputOptions {
  /// Options writing every message `verbosity` lets through into `output`.
  pub fn new(output: Arc<dyn Output>, verbosity: OutputVerbosity) -> Self {
    Self { output, verbosity }
  }

  /// The same verbosity, writing into `output` instead.
  pub fn with_output(&self, output: Arc<dyn Output>) -> Self {
    Self::new(output, self.verbosity)
  }

  pub fn heading(&self, message: impl Display) {
    self.write(OutputKind::Heading, &message);
  }

  pub fn success(&self, message: impl Display) {
    self.write(OutputKind::Success, &message);
  }

  pub fn warning(&self, message: impl Display) {
    self.write(OutputKind::Warning, &message);
  }

  pub fn failure(&self, message: impl Display) {
    self.write(OutputKind::Failure, &message);
  }

  pub fn info(&self, message: impl Display) {
    self.write(OutputKind::Info, &message);
  }

  pub fn error(&self, message: impl Display) {
    self.write(OutputKind::Error, &message);
  }

  pub fn verbose(&self, message: impl Display) {
    self.write(OutputKind::Verbose, &message);
  }

  /// Whether a message of `kind` would be rendered at all.
  ///
  /// The same test [`Self::write`] applies, published for a caller whose message costs something to build — a
  /// formatted size, a path turned into a string — so it can skip building it rather than build it to be dropped.
  pub const fn is_visible(&self, kind: OutputKind) -> bool {
    kind.is_visible_at(self.verbosity)
  }

  /// Sends one message of `kind`, when this verbosity renders that kind at all.
  pub fn write(&self, kind: OutputKind, message: &dyn Display) {
    if self.is_visible(kind) {
      self.output.write(kind, message);
    }
  }

  /// Sends a message captured earlier.
  pub fn write_record(&self, record: &OutputRecord) {
    self.output.write(record.get_channel(), &record.get_message());
  }

  pub const fn get_verbosity(&self) -> OutputVerbosity {
    self.verbosity
  }
}

impl Default for OutputOptions {
  fn default() -> Self {
    Self::new(Arc::new(NoopOutput), OutputVerbosity::Silent)
  }
}

#[cfg(test)]
mod tests {
  use std::sync::Arc;

  use super::{OutputOptions, OutputVerbosity};
  use crate::output_kind::OutputKind;
  use crate::output_record::OutputRecord;
  use crate::sink::RecordingOutput;

  fn messages(output: &RecordingOutput) -> Vec<String> {
    output
      .list_records()
      .into_iter()
      .map(|record| format!("{:?}:{}", record.get_channel(), record.get_message()))
      .collect()
  }

  #[test]
  fn filters_messages_by_verbosity() {
    let output: Arc<RecordingOutput> = Arc::new(RecordingOutput::default());
    let options: OutputOptions = OutputOptions::new(Arc::<RecordingOutput>::clone(&output), OutputVerbosity::Normal);

    options.heading("heading");
    options.success("success");
    options.warning("warning");
    options.failure("failure");
    options.info("normal");
    options.error("error");
    options.verbose("verbose");

    assert_eq!(
      messages(&output),
      vec![
        String::from("Heading:heading"),
        String::from("Success:success"),
        String::from("Warning:warning"),
        String::from("Failure:failure"),
        String::from("Info:normal"),
        String::from("Error:error"),
      ]
    );
  }

  #[test]
  fn answers_visibility_the_way_write_decides_it() {
    let output: Arc<RecordingOutput> = Arc::new(RecordingOutput::default());
    let normal: OutputOptions = OutputOptions::new(Arc::<RecordingOutput>::clone(&output), OutputVerbosity::Normal);
    let silent: OutputOptions = OutputOptions::new(output, OutputVerbosity::Silent);

    assert!(normal.is_visible(OutputKind::Info));
    assert!(!normal.is_visible(OutputKind::Verbose));
    assert!(!silent.is_visible(OutputKind::Info));
    assert!(silent.is_visible(OutputKind::Error));
  }

  #[test]
  fn silent_verbosity_mutes_chatter_but_never_failures() {
    let output: Arc<RecordingOutput> = Arc::new(RecordingOutput::default());
    let options: OutputOptions = OutputOptions::new(Arc::<RecordingOutput>::clone(&output), OutputVerbosity::Silent);

    options.heading("heading");
    options.success("success");
    options.warning("warning");
    options.failure("failure");
    options.info("normal");
    options.error("error");
    options.verbose("verbose");

    assert_eq!(
      messages(&output),
      vec![String::from("Failure:failure"), String::from("Error:error")]
    );
  }

  #[test]
  fn forwards_every_message_at_verbose_verbosity() {
    let output: Arc<RecordingOutput> = Arc::new(RecordingOutput::default());
    let options: OutputOptions = OutputOptions::new(Arc::<RecordingOutput>::clone(&output), OutputVerbosity::Verbose);

    options.info("normal");
    options.error("error");
    options.verbose("verbose");

    assert_eq!(
      messages(&output),
      vec![
        String::from("Info:normal"),
        String::from("Error:error"),
        String::from("Verbose:verbose"),
      ]
    );
  }

  #[test]
  fn replays_a_record_without_re_deciding_visibility() {
    let output: Arc<RecordingOutput> = Arc::new(RecordingOutput::default());
    let options: OutputOptions = OutputOptions::new(Arc::<RecordingOutput>::clone(&output), OutputVerbosity::Silent);

    options.write_record(&OutputRecord::new(OutputKind::Verbose, "detail"));

    assert_eq!(messages(&output), vec![String::from("Verbose:detail")]);
  }

  #[test]
  fn keeps_its_verbosity_when_redirected_to_another_sink() {
    let first: Arc<RecordingOutput> = Arc::new(RecordingOutput::default());
    let second: Arc<RecordingOutput> = Arc::new(RecordingOutput::default());
    let options: OutputOptions = OutputOptions::new(Arc::<RecordingOutput>::clone(&first), OutputVerbosity::Normal);
    let redirected: OutputOptions = options.with_output(Arc::<RecordingOutput>::clone(&second));

    redirected.info("normal");
    redirected.verbose("verbose");

    assert_eq!(redirected.get_verbosity(), OutputVerbosity::Normal);
    assert!(messages(&first).is_empty());
    assert_eq!(messages(&second), vec![String::from("Info:normal")]);
  }
}
