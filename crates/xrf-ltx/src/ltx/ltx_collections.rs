use std::sync::Arc;

use xrf_collections::OrderedMap;

use crate::ltx::Section;

/// Fields of a resolved section, in written order.
///
/// Text is `Arc<str>` because inheritance copies a parent's fields into every child, so most of it is shared: 293,441
/// resolved fields of a vanilla tree have 10,583 distinct key names.
pub(crate) type SectionData = OrderedMap<Arc<str>, Arc<str>>;

/// Sections of a resolved config, in declared order.
pub(crate) type LtxSections = OrderedMap<String, Section>;
