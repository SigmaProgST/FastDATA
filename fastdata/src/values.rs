//! Accepted shapes for column/value input.
use std::{collections::{BTreeMap, HashMap}, hash::BuildHasher};

use crate::Value;

/// Anything that can describe the columns to write.
///
/// Values can be supplied as a single `(column, value)` pair, a tuple of pairs,
/// an array, a `Vec`, or a map. For collections with mixed Rust value types,
/// convert each value to [`Value`] first.
pub trait IntoValues<'a> {
    /// Converts the input into column/value pairs.
    /// - `self`: Pair, tuple of pairs, array, slice, vector or map.
    /// - Returns: Column/value pairs.
    /// - Panics/Errors: None.
    ///
    /// ```
    /// use fastdata::IntoValues;
    /// assert_eq!(( ("name", "Ana"), ("age", 30) ).into_values().len(), 2);
    /// ```
    fn into_values(self) -> Vec<(&'a str, Value)>;
}

impl<'a, V: Into<Value>> IntoValues<'a> for (&'a str, V) {
    fn into_values(self) -> Vec<(&'a str, Value)> {
        vec![(self.0, self.1.into())]
    }
}

macro_rules! tuples {
    ($($v:ident $i:tt),+) => {
        impl<'a, $($v: Into<Value>),+> IntoValues<'a> for ($((&'a str, $v),)+) {
            fn into_values(self) -> Vec<(&'a str, Value)> {
                vec![$(((self.$i).0, (self.$i).1.into())),+]
            }
        }
    };
}

tuples!(A 0);
tuples!(A 0, B 1);
tuples!(A 0, B 1, C 2);
tuples!(A 0, B 1, C 2, D 3);
tuples!(A 0, B 1, C 2, D 3, E 4);
tuples!(A 0, B 1, C 2, D 3, E 4, F 5);
tuples!(A 0, B 1, C 2, D 3, E 4, F 5, G 6);
tuples!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7);
tuples!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8);
tuples!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9);
tuples!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10);
tuples!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11);

impl<'a, V: Into<Value>, const N: usize> IntoValues<'a> for [(&'a str, V); N] {
    fn into_values(self) -> Vec<(&'a str, Value)> {
        self.into_iter().map(|(column, value)| (column, value.into())).collect()
    }
}

impl<'a, V: Into<Value>> IntoValues<'a> for Vec<(&'a str, V)> {
    fn into_values(self) -> Vec<(&'a str, Value)> {
        self.into_iter().map(|(column, value)| (column, value.into())).collect()
    }
}

impl<'a, 's, V: Clone + Into<Value>> IntoValues<'a> for &'s [(&'a str, V)] {
    fn into_values(self) -> Vec<(&'a str, Value)> {
        self.iter()
            .map(|(column, value)| (*column, value.clone().into()))
            .collect()
    }
}

impl<'a, 's, V: Clone + Into<Value>, const N: usize> IntoValues<'a> for &'s [(&'a str, V); N] {
    fn into_values(self) -> Vec<(&'a str, Value)> {
        self.iter()
            .map(|(column, value)| (*column, value.clone().into()))
            .collect()
    }
}

impl<'a, 's, V: Clone + Into<Value>> IntoValues<'a> for &'s Vec<(&'a str, V)> {
    fn into_values(self) -> Vec<(&'a str, Value)> {
        self.iter()
            .map(|(column, value)| (*column, value.clone().into()))
            .collect()
    }
}

impl<'a, V: Into<Value>, S: BuildHasher> IntoValues<'a> for HashMap<&'a str, V, S> {
    fn into_values(self) -> Vec<(&'a str, Value)> {
        self.into_iter().map(|(column, value)| (column, value.into())).collect()
    }
}

impl<'a, 's, V: Clone + Into<Value>, S: BuildHasher> IntoValues<'a> for &'s HashMap<&'a str, V, S> {
    fn into_values(self) -> Vec<(&'a str, Value)> {
        self.iter()
            .map(|(column, value)| (*column, value.clone().into()))
            .collect()
    }
}

impl<'a, V: Into<Value>> IntoValues<'a> for BTreeMap<&'a str, V> {
    fn into_values(self) -> Vec<(&'a str, Value)> {
        self.into_iter().map(|(column, value)| (column, value.into())).collect()
    }
}

impl<'a, 's, V: Clone + Into<Value>> IntoValues<'a> for &'s BTreeMap<&'a str, V> {
    fn into_values(self) -> Vec<(&'a str, Value)> {
        self.iter()
            .map(|(column, value)| (*column, value.clone().into()))
            .collect()
    }
}

// Borrowed maps with owned String keys can also be used directly without
// cloning or leaking their keys; only their values need to be cloned.
impl<'a, V: Clone + Into<Value>, S: BuildHasher> IntoValues<'a> for &'a HashMap<String, V, S> {
    fn into_values(self) -> Vec<(&'a str, Value)> {
        self.iter()
            .map(|(column, value)| (column.as_str(), value.clone().into()))
            .collect()
    }
}

impl<'a, V: Clone + Into<Value>> IntoValues<'a> for &'a BTreeMap<String, V> {
    fn into_values(self) -> Vec<(&'a str, Value)> {
        self.iter()
            .map(|(column, value)| (column.as_str(), value.clone().into()))
            .collect()
    }
}
