use std::fmt::{Display, Formatter, Result as FmtResult};

/// Why a name taken from data cannot be one file or directory name on every host.
///
/// The rule is the same on every host, so a name written on Linux is never one Windows would read otherwise. It holds
/// what would go wrong without an error; a character Windows refuses itself, such as `*`, fails the write that meets
/// it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HostNameFault {
  /// Empty, `.`, `..`, or holding a separator or a colon: not one name below the directory it is joined to.
  Escape,
  /// A name Windows opens as a device in any directory, so what is written there is lost or blocks.
  Device,
  /// A dot or a space at the end, which Windows drops, so the file takes another name or replaces another file.
  Ending,
}

impl HostNameFault {
  /// Refuses `name` unless it is one ordinary name on every host.
  ///
  /// # Errors
  ///
  /// Returns the fault, which reads on from the name in a message.
  pub(crate) fn check(name: &str) -> Result<(), Self> {
    // With neither separator nor colon, a name is one component on every host unless it is empty, `.` or `..`: no
    // prefix, root or second component is left to parse. One byte scan, as a three-character `contains` loops per
    // character.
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

  /// Whether Windows reserves `name` for a device: it reads one up to the first dot, whatever follows, and without the
  /// spaces before that dot. Only Windows 11 takes a device name with an extension for an ordinary file.
  fn is_device(name: &str) -> bool {
    let Some((head, tail)) = name.as_bytes().split_first_chunk::<3>() else {
      return false;
    };
    // Cut only for a name that opens as a device does, which hardly any does.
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
      // One to nine, no port zero being reserved; the superscripts `¹`, `²` and `³` count as digits.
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
    // The Windows spellings are refused on Linux too, where they would otherwise write innocent file names and escape
    // on the host that reads them back.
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
        // An extension, and the spaces before it, change nothing to Windows.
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
