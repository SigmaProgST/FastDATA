//! Accepted shapes for column/value input.
use std::{
    collections::{BTreeMap, HashMap},
    hash::BuildHasher,
};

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

/// Collections consumed by value: each entry is moved into the result.
macro_rules! owned {
    ($([$($generics:tt)*] $collection:ty),* $(,)?) => {$(
        impl<'a, V: Into<Value>, $($generics)*> IntoValues<'a> for $collection {
            fn into_values(self) -> Vec<(&'a str, Value)> {
                self.into_iter().map(|(column, value)| (column, value.into())).collect()
            }
        }
    )*};
}

/// Borrowed collections, with `&str` or `String` keys: values are cloned.
macro_rules! borrowed {
    ($([$($generics:tt)*] $collection:ty),* $(,)?) => {$(
        impl<'a, V: Clone + Into<Value>, $($generics)*> IntoValues<'a> for &'a $collection {
            fn into_values(self) -> Vec<(&'a str, Value)> {
                self.iter().map(|(column, value)| (&**column, value.clone().into())).collect()
            }
        }
    )*};
}

owned!(
    [const N: usize] [(&'a str, V); N],
    [] Vec<(&'a str, V)>,
    [S: BuildHasher] HashMap<&'a str, V, S>,
    [] BTreeMap<&'a str, V>,
);

borrowed!(
    [] [(&'a str, V)],
    [const N: usize] [(&'a str, V); N],
    [] Vec<(&'a str, V)>,
    [S: BuildHasher] HashMap<&'a str, V, S>,
    [] BTreeMap<&'a str, V>,
    [S: BuildHasher] HashMap<String, V, S>,
    [] BTreeMap<String, V>,
);
