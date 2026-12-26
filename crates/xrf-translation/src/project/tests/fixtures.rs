use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayMountMode, XrayRoots};

/// Renders a string table with one entry.
pub(crate) fn table(id: &str, text: &str) -> String {
  format!("<string_table>\n\t<string id=\"{id}\">\n\t\t<text>{text}</text>\n\t</string>\n</string_table>")
}

/// Returns a generated tree as one root.
///
/// `Directory` and not `Auto`, which would search above the build directory for an installation.
pub(crate) fn roots(root: &str) -> XrayRoots {
  XrayRoots::one(GeneratedResources::path(root), XrayMountMode::Directory)
}
