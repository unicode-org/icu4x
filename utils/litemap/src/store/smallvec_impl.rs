// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use super::vec_impl::{map_f, map_f_mut, sort_and_dedup, MapF, MapFMut};
use super::*;
use smallvec::{Array, SmallVec};

/// ✨ *Enabled with the `smallvec` Cargo feature.*
impl<K, V, const N: usize> StoreConstEmpty<K, V> for SmallVec<[(K, V); N]> {
    const EMPTY: SmallVec<[(K, V); N]> = SmallVec::new_const();
}

/// ✨ *Enabled with the `smallvec` Cargo feature.*
impl<K, V, A: Array<Item = (K, V)>> Store<K, V> for SmallVec<A> {
    #[inline]
    fn lm_len(&self) -> usize {
        self.as_slice().len()
    }

    #[inline]
    fn lm_is_empty(&self) -> bool {
        self.as_slice().is_empty()
    }

    #[inline]
    fn lm_get(&self, index: usize) -> Option<(&K, &V)> {
        self.as_slice().get(index).map(map_f)
    }

    #[inline]
    fn lm_last(&self) -> Option<(&K, &V)> {
        self.as_slice().last().map(map_f)
    }

    #[inline]
    fn lm_binary_search_by<F>(&self, mut cmp: F) -> Result<usize, usize>
    where
        F: FnMut(&K) -> Ordering,
    {
        self.as_slice().binary_search_by(|(k, _)| cmp(k))
    }
}

/// ✨ *Enabled with the `smallvec` Cargo feature.*
impl<K, V, A: Array<Item = (K, V)>> StoreSlice<K, V> for SmallVec<A> {
    type Slice = [(K, V)];

    #[inline]
    fn lm_get_range(&self, range: Range<usize>) -> Option<&Self::Slice> {
        self.as_slice().get(range)
    }
}

/// ✨ *Enabled with the `smallvec` Cargo feature.*
impl<K, V, A: Array<Item = (K, V)>> StoreMut<K, V> for SmallVec<A> {
    #[inline]
    fn lm_with_capacity(capacity: usize) -> Self {
        Self::with_capacity(capacity)
    }

    #[inline]
    fn lm_reserve(&mut self, additional: usize) {
        self.reserve(additional)
    }

    #[inline]
    fn lm_get_mut(&mut self, index: usize) -> Option<(&K, &mut V)> {
        self.as_mut_slice().get_mut(index).map(map_f_mut)
    }

    #[inline]
    fn lm_push(&mut self, key: K, value: V) {
        self.push((key, value))
    }

    #[inline]
    fn lm_insert(&mut self, index: usize, key: K, value: V) {
        self.insert(index, (key, value))
    }

    #[inline]
    fn lm_remove(&mut self, index: usize) -> (K, V) {
        self.remove(index)
    }

    #[inline]
    fn lm_clear(&mut self) {
        self.clear()
    }
}

/// ✨ *Enabled with the `smallvec` Cargo feature.*
impl<K: Ord, V, A: Array<Item = (K, V)>> StoreBulkMut<K, V> for SmallVec<A> {
    #[inline]
    fn lm_retain<F>(&mut self, mut predicate: F)
    where
        F: FnMut(&K, &V) -> bool,
    {
        self.retain(|kv| predicate(&kv.0, &kv.1))
    }

    /// Extends this store with items from an iterator.
    ///
    /// It uses a two-pass (sort + dedup) approach to avoid any potential quadratic costs.
    ///
    /// The asymptotic worst case complexity is O((n + m) log(n + m)), where `n`
    /// is the number of elements already in `self` and `m` is the number of elements
    /// in the iterator. The best case complexity is O(m), when the input iterator is
    /// already sorted, keys aren't duplicated and all keys sort after the existing ones.
    #[inline]
    fn lm_extend<I>(&mut self, iter: I)
    where
        I: IntoIterator<Item = (K, V)>,
    {
        let sorted_len = self.len();
        self.extend(iter);
        let new_len = sort_and_dedup(self, sorted_len);
        self.truncate(new_len);
    }
}

/// ✨ *Enabled with the `smallvec` Cargo feature.*
impl<K: Ord, V, A: Array<Item = (K, V)>> StoreFromIterable<K, V> for SmallVec<A> {
    #[inline]
    fn lm_sort_from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let mut v = Self::new();
        v.lm_extend(iter);
        v
    }
}

/// ✨ *Enabled with the `smallvec` Cargo feature.*
impl<'a, K: 'a, V: 'a, A: Array<Item = (K, V)>> StoreIterable<'a, K, V> for SmallVec<A> {
    type KeyValueIter = core::iter::Map<core::slice::Iter<'a, (K, V)>, MapF<K, V>>;

    #[inline]
    fn lm_iter(&'a self) -> Self::KeyValueIter {
        self.as_slice().iter().map(map_f)
    }
}

/// ✨ *Enabled with the `smallvec` Cargo feature.*
impl<'a, K: 'a, V: 'a, A: Array<Item = (K, V)>> StoreIterableMut<'a, K, V> for SmallVec<A> {
    type KeyValueIterMut = core::iter::Map<core::slice::IterMut<'a, (K, V)>, MapFMut<K, V>>;

    #[inline]
    fn lm_iter_mut(&'a mut self) -> Self::KeyValueIterMut {
        self.as_mut_slice().iter_mut().map(map_f_mut)
    }
}

/// ✨ *Enabled with the `smallvec` Cargo feature.*
impl<K, V, A: Array<Item = (K, V)>> StoreIntoIterator<K, V> for SmallVec<A> {
    type KeyValueIntoIter = smallvec::IntoIter<A>;

    #[inline]
    fn lm_into_iter(self) -> Self::KeyValueIntoIter {
        IntoIterator::into_iter(self)
    }

    #[inline]
    fn lm_extend_end(&mut self, other: Self) {
        self.extend(other)
    }

    #[inline]
    fn lm_extend_start(&mut self, other: Self) {
        self.insert_many(0, other)
    }
}

/// ✨ *Enabled with the `smallvec` Cargo feature.*
impl<K, V, A: Array<Item = (K, V)>> StoreFromIterator<K, V> for SmallVec<A> {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LiteMap;
    use alloc::borrow::ToOwned;
    use alloc::string::String;
    use alloc::vec::Vec;

    #[test]
    fn test_smallvec_impl() {
        // Inline capacity 0 (always spilled to heap)
        crate::testing::check_store_full::<SmallVec<[(u32, u64); 0]>>();
        // Small inline capacity (starts inline, spills to heap)
        crate::testing::check_store_full::<SmallVec<[(u32, u64); 4]>>();
        // Large inline capacity (stays inline throughout)
        crate::testing::check_store_full::<SmallVec<[(u32, u64); 32]>>();
    }

    #[test]
    fn test_smallvec_const_capacity_and_slice() {
        const EMPTY: LiteMap<u32, &str, SmallVec<[(u32, &str); 4]>> = LiteMap::new();
        const EMPTY_DROP: LiteMap<u32, String, SmallVec<[(u32, String); 4]>> = LiteMap::new();
        const EMPTY_ZERO: LiteMap<u32, String, SmallVec<[(u32, String); 0]>> = LiteMap::new();
        assert!(EMPTY.is_empty());
        assert!(EMPTY_DROP.is_empty());
        assert!(EMPTY_ZERO.is_empty());

        let mut map: LiteMap<u32, &str, SmallVec<[(u32, &str); 4]>> = LiteMap::with_capacity(4);
        assert!(!map.values.spilled());
        map.values.lm_reserve(4);
        assert!(!map.values.spilled());

        let spilled_cap: LiteMap<u32, &str, SmallVec<[(u32, &str); 4]>> = LiteMap::with_capacity(5);
        assert!(spilled_cap.values.spilled());
        assert!(spilled_cap.values.capacity() >= 5);

        map.insert(3, "c");
        map.insert(1, "a");
        map.insert(2, "b");
        assert!(!map.values.spilled());
        assert_eq!(map.get(&2), Some(&"b"));
        assert_eq!(map.as_slice(), &[(1, "a"), (2, "b"), (3, "c")]);
        assert_eq!(map.as_sliced().len(), 3);
        assert_eq!(map.get_indexed(1), Some((&2, &"b")));
        assert_eq!(
            map.get_indexed_range(0..2).map(|m| m.values),
            Some(&[(1, "a"), (2, "b")][..])
        );
        assert_eq!(map.get_indexed_range(1..1).map(|m| m.values), Some(&[][..]));
        assert_eq!(map.get_indexed_range(0..10), None);
        #[expect(clippy::reversed_empty_ranges)]
        let reversed = map.get_indexed_range(3..2);
        assert_eq!(reversed, None);

        // FromIterator / collect with duplicates (last value wins)
        let collected: LiteMap<u32, &str, SmallVec<[(u32, &str); 4]>> =
            [(2, "old"), (1, "a"), (2, "new")].into_iter().collect();
        assert_eq!(collected.len(), 2);
        assert_eq!(collected.get(&1), Some(&"a"));
        assert_eq!(collected.get(&2), Some(&"new"));
        assert!(!collected.values.spilled());
    }

    #[test]
    fn test_smallvec_iterators_and_borrowed_lifetimes() {
        let k1 = "alpha".to_owned();
        let k2 = "beta".to_owned();
        let k3 = "gamma".to_owned();
        let mut map: LiteMap<&str, u32, SmallVec<[(&str, u32); 4]>> = LiteMap::new();
        map.insert(k2.as_str(), 2);
        map.insert(k1.as_str(), 1);
        map.insert(k3.as_str(), 3);

        assert_eq!(
            map.iter().collect::<Vec<_>>(),
            alloc::vec![(&"alpha", &1), (&"beta", &2), (&"gamma", &3)]
        );
        assert_eq!(
            map.iter().rev().collect::<Vec<_>>(),
            alloc::vec![(&"gamma", &3), (&"beta", &2), (&"alpha", &1)]
        );
        assert_eq!(
            (&map).into_iter().collect::<Vec<_>>(),
            alloc::vec![(&"alpha", &1), (&"beta", &2), (&"gamma", &3)]
        );

        for (_, v) in map.iter_mut().rev() {
            *v *= 10;
        }
        for (_, v) in &mut map {
            *v += 1;
        }
        assert_eq!(
            map.iter().collect::<Vec<_>>(),
            alloc::vec![(&"alpha", &11), (&"beta", &21), (&"gamma", &31)]
        );
    }

    #[test]
    fn test_smallvec_extend_start_and_end() {
        // Extend at start (inline -> inline -> spilled)
        let mut a: SmallVec<[(u32, &str); 4]> = SmallVec::from_iter([(3, "c"), (4, "d")]);
        let b: SmallVec<[(u32, &str); 4]> = SmallVec::from_iter([(1, "a"), (2, "b")]);
        a.lm_extend_start(b);
        assert_eq!(a.as_slice(), &[(1, "a"), (2, "b"), (3, "c"), (4, "d")]);
        assert!(!a.spilled());

        let c: SmallVec<[(u32, &str); 4]> = SmallVec::from_iter([(0, "z")]);
        a.lm_extend_start(c);
        assert_eq!(
            a.as_slice(),
            &[(0, "z"), (1, "a"), (2, "b"), (3, "c"), (4, "d")]
        );
        assert!(a.spilled());

        // Edge cases: empty self, empty other, both empty
        let mut empty: SmallVec<[(u32, &str); 4]> = SmallVec::new();
        empty.lm_extend_start(SmallVec::new());
        assert!(empty.is_empty());

        empty.lm_extend_start(SmallVec::from_iter([(1, "a"), (2, "b")]));
        assert_eq!(empty.as_slice(), &[(1, "a"), (2, "b")]);

        empty.lm_extend_start(SmallVec::new());
        assert_eq!(empty.as_slice(), &[(1, "a"), (2, "b")]);

        // Disjoint prepend & append via LiteMap::extend_from_litemap
        let mut map: LiteMap<u32, &str, SmallVec<[(u32, &str); 4]>> =
            [(3, "c"), (4, "d")].into_iter().collect();
        let before: LiteMap<u32, &str, SmallVec<[(u32, &str); 4]>> =
            [(1, "a"), (2, "b")].into_iter().collect();
        assert!(map.extend_from_litemap(before).is_none());
        assert_eq!(map.as_slice(), &[(1, "a"), (2, "b"), (3, "c"), (4, "d")]);
        assert!(!map.values.spilled());

        let after: LiteMap<u32, &str, SmallVec<[(u32, &str); 4]>> =
            [(5, "e"), (6, "f")].into_iter().collect();
        assert!(map.extend_from_litemap(after).is_none());
        assert_eq!(
            map.as_slice(),
            &[(1, "a"), (2, "b"), (3, "c"), (4, "d"), (5, "e"), (6, "f")]
        );
        assert!(map.values.spilled());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn test_smallvec_serde() {
        let mut map: LiteMap<u32, String, SmallVec<[(u32, String); 4]>> = LiteMap::new();
        map.insert(1, "jat".to_owned());
        map.insert(4, "sei".to_owned());
        map.insert(3, "saam".to_owned());
        map.insert(2, "ji".to_owned());

        let json = serde_json::to_string(&map).unwrap();
        assert_eq!(json, r#"{"1":"jat","2":"ji","3":"saam","4":"sei"}"#);

        let deserialized: LiteMap<u32, String, SmallVec<[(u32, String); 4]>> =
            serde_json::from_str(&json).unwrap();
        assert_eq!(map, deserialized);
        assert!(!deserialized.values.spilled());

        // Out-of-order + duplicate keys (last value wins) + spilling past inline capacity
        let out_of_order_json = r#"{"5":"ng","2":"old","1":"jat","2":"ji","4":"sei","3":"saam"}"#;
        let spilled: LiteMap<u32, String, SmallVec<[(u32, String); 4]>> =
            serde_json::from_str(out_of_order_json).unwrap();
        assert_eq!(spilled.len(), 5);
        assert_eq!(spilled.get(&2).map(String::as_str), Some("ji"));
        assert!(spilled.values.spilled());

        // Tuple keys (human-readable sequence path)
        type TupleKey = (u32, String);
        let mut tuple_map: LiteMap<TupleKey, String, SmallVec<[(TupleKey, String); 4]>> =
            LiteMap::new();
        tuple_map.insert((2, "b".to_owned()), "two".to_owned());
        tuple_map.insert((1, "a".to_owned()), "one".to_owned());
        let tuple_json = serde_json::to_string(&tuple_map).unwrap();
        let tuple_rt: LiteMap<TupleKey, String, SmallVec<[(TupleKey, String); 4]>> =
            serde_json::from_str(&tuple_json).unwrap();
        assert_eq!(tuple_map, tuple_rt);
        assert!(!tuple_rt.values.spilled());

        // Non-human-readable postcard roundtrip (inline)
        let bytes = postcard::to_stdvec(&map).unwrap();
        let postcard_rt: LiteMap<u32, String, SmallVec<[(u32, String); 4]>> =
            postcard::from_bytes(&bytes).unwrap();
        assert_eq!(map, postcard_rt);
        assert!(!postcard_rt.values.spilled());
    }
}
