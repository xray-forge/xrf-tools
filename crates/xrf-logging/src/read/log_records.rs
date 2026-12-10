use std::io::{self, BufRead};

use crate::read::log_line_read::LogLineRead;
use crate::read::log_record::LogRecord;
use crate::read::log_record_head::LogRecordHead;

/// Records of a log file read from an offset, each whole, in bounded memory ([`Self::LONGEST_LINE`]). Lines before the
/// first record are skipped. An unended last line is shown marked, and its record is read again later with what was
/// written since.
pub struct LogRecords<R: BufRead> {
  reader: R,
  /// Byte offset of the next read.
  offset: u64,
  /// Offset a later read starts at: after the last whole line, or at the start of a record with an unended line.
  end: u64,
  /// Last record read, held until a following line ends it.
  pending: Option<LogRecord>,
  line: Vec<u8>,
}

impl<R: BufRead> LogRecords<R> {
  /// Maximum bytes kept per line; longer lines are cut.
  pub const LONGEST_LINE: usize = 16 * 1024;

  /// Marker appended to a line the file ends within.
  pub const NOT_ENDED: &'static str = " [line not ended yet]";

  /// Creates records over `reader`, whose first byte is at `offset`.
  pub fn new(reader: R, offset: u64) -> Self {
    Self {
      reader,
      offset,
      end: offset,
      pending: None,
      line: Vec::new(),
    }
  }

  /// Returns the offset a later read starts at: past every returned record, or at a record whose last line was unended.
  pub fn get_end(&self) -> u64 {
    self.end
  }

  /// Reads the next line without its ending, cut at [`Self::LONGEST_LINE`] and marked [`Self::NOT_ENDED`] when the file
  /// ends within it; `None` at end of file.
  ///
  /// # Errors
  ///
  /// Returns the invalid error.
  fn read_line(&mut self) -> io::Result<Option<LogLineRead>> {
    let start: u64 = self.offset;
    let mut length: usize = 0;
    let mut is_ended: bool = false;

    self.line.clear();

    while !is_ended {
      let available: &[u8] = self.reader.fill_buf()?;

      if available.is_empty() {
        break;
      }

      let ended: Option<usize> = available.iter().position(|byte| *byte == b'\n');
      let taken: usize = ended.map_or(available.len(), |index| index + 1);
      let room: usize = Self::LONGEST_LINE.saturating_sub(self.line.len());

      self.line.extend_from_slice(&available[..taken.min(room)]);
      self.reader.consume(taken);
      length += taken;
      self.offset += taken as u64;
      is_ended = ended.is_some();
    }

    if length == 0 {
      return Ok(None);
    }

    // The ending is none of the line's bytes: a line of just the longest length is whole.
    length -= usize::from(is_ended);

    let mut text: String = String::from_utf8_lossy(&self.line).into_owned();

    text.truncate(text.trim_end_matches(['\n', '\r']).len());

    if length > self.line.len() {
      text.push_str(&format!(" [line cut at {} of its {length} bytes]", Self::LONGEST_LINE));
    }

    if is_ended {
      self.end = self.offset;
    } else {
      text.push_str(Self::NOT_ENDED);
    }

    Ok(Some(LogLineRead { start, text, is_ended }))
  }
}

impl<R: BufRead> Iterator for LogRecords<R> {
  type Item = LogRecord;

  /// Returns the next record; a read failure ends the records.
  fn next(&mut self) -> Option<LogRecord> {
    loop {
      let Ok(Some(line)) = self.read_line() else {
        return self.pending.take();
      };

      match LogRecordHead::parse(&line.text) {
        Some(head) => {
          let record: LogRecord = LogRecord::new(&head, line.start, self.offset, &line.text);

          if let Some(done) = self.pending.replace(record) {
            return Some(done);
          }
        }
        None => {
          if let Some(record) = &mut self.pending {
            record.push_line(&line.text, self.offset);

            if !line.is_ended {
              self.end = record.get_start();
            }
          }
        }
      }
    }
  }
}
