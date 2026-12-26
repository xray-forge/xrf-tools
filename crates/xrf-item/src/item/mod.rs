//! Items read from config sections, their categories, and the item list of a tree.

#[expect(clippy::module_inception, reason = "a file is named for the type it holds")]
mod item;
mod item_category;
mod item_category_entry;
mod item_list;

pub use item::Item;
pub use item_category::ItemCategory;
pub use item_category_entry::{ITEM_CATEGORIES, ItemCategoryEntry};
pub use item_list::ItemList;
