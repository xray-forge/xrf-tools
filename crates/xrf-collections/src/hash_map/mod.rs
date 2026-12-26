//! The workspace's [`HashMap`] and the standard library's `hash_map` types: its entry and iterators.

mod hash_map;

pub use std::collections::hash_map::{Entry, IntoIter, IntoKeys, IntoValues, Iter, IterMut};

pub use self::hash_map::{HashMap, StdHashMap};
