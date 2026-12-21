//! The workspace's [`HashMap`] beside the standard library's `hash_map` types it hands out, as `std::collections`
//! keeps its map beside them: its entry, from `entry` through `Deref`, and its iterators.

mod hash_map;

pub use std::collections::hash_map::{Entry, IntoIter, IntoKeys, IntoValues, Iter, IterMut};

pub use self::hash_map::{HashMap, StdHashMap};
