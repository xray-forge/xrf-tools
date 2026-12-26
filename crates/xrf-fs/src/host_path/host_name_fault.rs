use std::fmt::{Display, Formatter, Result as FmtResult};

/// Reason a name taken from data is not a safe file or directory name.
///
/// The rules are the same on every host and cover only names that go wrong without an error. A character Windows
/// refuses itself, such as `*`, fails when the file is written.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HostNameFault {
  /// Empty, `.`, `..`, or holding a separator or a colon.
  Escape,
  /// Reserved by Windows for a device in any directory, so a write there is lost or blocks.
  Device,
  /// Ends in a dot or a space, which Windows drops, so the write reaches another name.
  Ending,
}

impl HostNameFault {
  /// Checks that `name` is one ordinary file name on every host.
  ///
  /// # Errors
  ///
  /// Returns the fault; its text continues a message that starts with the name.
  pub(crate) fn check(name: &str) -> Result<(), Self> {
    // Without a separator or colon, only an empty name, `.` and `..` are not one ordinary component. Bytes are scanned
    // once, as `contains` with three characters loops per character.
    if matches!(name, "" | "." | "..") || name.bytes().any(|byte| matches!(byte, b'\\' | b'/' | b':')) {
      return Err(Self::Escape);
    }

    if Self::is_device(name) {
      return Err(Self::Device);
    }

    if matches!(name.as_bytes(), [.., b'.' | b' ']) {
      return Err(Self::Ending);
    }

    Ok(())
  }

  /// Returns whether Windows reserves `name` for a device. It compares the text up to the first dot, without the spaces
  /// before that dot; only Windows 11 treats a device name with an extension as an ordinary file.
  fn is_device(name: &str) -> bool {
    let Some((head, tail)) = name.as_bytes().split_first_chunk::<3>() else {
      return false;
    };
    // Runs only for the few names that start like a device.
    let cut_stem = || {
      tail
        .split(|byte| *byte == b'.')
        .next()
        .unwrap_or_default()
        .trim_ascii_end()
    };

    match &head.map(|byte| byte.to_ascii_lowercase()) {
      b"nul" | b"aux" | b"prn" => cut_stem().is_empty(),
      b"con" => {
        let stem: &[u8] = cut_stem();

        stem.is_empty() || stem.eq_ignore_ascii_case(b"in$") || stem.eq_ignore_ascii_case(b"out$")
      }
      // Ports run from one to nine, and the superscripts `¹`, `²` and `³` count as digits.
      b"com" | b"lpt" => matches!(cut_stem(), [b'1'..=b'9'] | [0xc2, 0xb9 | 0xb2 | 0xb3]),
      _ => false,
    }
  }
}

impl Display for HostNameFault {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    formatter.write_str(match self {
      Self::Escape => "must be a single file name, without a separator, a drive, or a traversal",
      Self::Device => "must not be a name Windows reserves for a device",
      Self::Ending => "must not end in a dot or a space, which Windows drops",
    })
  }
}

#[cfg(test)]
mod tests {
  use super::HostNameFault;

  fn assert_fault(fault: HostNameFault, names: &[&str]) {
    for name in names {
      assert_eq!(HostNameFault::check(name), Err(fault), "'{name}'");
    }
  }

  #[test]
  fn refuses_a_name_that_is_not_one_component() {
    // Linux reads the Windows spellings as ordinary names, but they would escape on Windows.
    assert_fault(
      HostNameFault::Escape,
      &[
        "",
        ".",
        "..",
        "..\\outside",
        "../outside",
        "nested\\name",
        "nested/name",
        "\\rooted",
        "/rooted",
        "C:\\outside",
        "C:outside",
        "name:stream",
      ],
    );
  }

  #[test]
  fn refuses_a_name_windows_opens_as_a_device() {
    assert_fault(
      HostNameFault::Device,
      &[
        "NUL",
        "con",
        "Aux",
        "prn",
        "COM1",
        "lpt9",
        "COM¹",
        "LPT³",
        "CONIN$",
        "conout$",
        // Windows ignores the extension and the spaces before it.
        "nul.ltx",
        "NUL.tar.gz",
        "con .dds",
        "com1.",
        "aux ",
      ],
    );
  }

  #[test]
  fn refuses_an_ending_windows_drops() {
    assert_fault(
      HostNameFault::Ending,
      &["name.", "name ", "name.ltx.", "name. .", "...", " "],
    );
  }

  #[test]
  fn accepts_a_name_that_only_resembles_a_refused_one() {
    for name in [
      "console",
      "configs",
      "conin",
      "nuls",
      "nul_1.ltx",
      "my.nul",
      " nul",
      "auxiliary.dds",
      "com",
      "com0",
      "com10",
      "lpt",
      "comрус",
      "пол",
      ".gitignore",
      "...dds",
      "name .dds",
    ] {
      assert_eq!(HostNameFault::check(name), Ok(()), "'{name}'");
    }
  }
}
