use std::{
    borrow::Borrow,
    collections::{hash_map, HashMap},
    hash::Hash,
};

#[cfg(test)]
mod tests;

/// A collection that counts the number of times specific values are added to the counter.
#[derive(Debug, Clone)]
pub struct Counter<T> {
    counters: HashMap<T, usize>,
}

impl<T> Counter<T> {
    /// Create a new empty counter.
    pub fn new() -> Self {
        Self {
            counters: Default::default(),
        }
    }

    /// Clear all values from the counter.
    pub fn clear(&mut self) {
        self.counters.clear();
    }

    /// Return an iterator that iterates over the values in the counter.
    pub fn keys(&self) -> impl Iterator<Item = &T> {
        self.counters.keys()
    }

    /// Get the sum of all value counts in the counter.
    pub fn total(&self) -> usize {
        self.counters.values().sum()
    }

    /// Get a vector of the most common values seen by the counter, sorted in descending order.
    /// Ties are broken in unspecified order and should not be relied upon.
    pub fn most_common(&self) -> Vec<(&T, usize)> {
        let mut elements = self
            .counters
            .iter()
            .map(|(k, v)| (k, *v))
            .collect::<Vec<_>>();
        elements.sort_by_key(|a| std::cmp::Reverse(a.1));
        elements
    }

    /// Get the number of unique values in the counter.
    pub fn len(&self) -> usize {
        self.counters.len()
    }

    /// Check if the counter is empty (no values have been counted).
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Get an iterator over each `(value, count)` entry in the counter.
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            inner: self.counters.iter(),
        }
    }
}

impl<T> Counter<T>
where
    T: Hash + Eq,
{
    /// Add a new occurrence of the value `v` to the counter. The updated count for `v` will be
    /// returned.
    pub fn add(&mut self, v: T) -> usize {
        self.add_count(v, 1)
    }

    /// Add `n` occurrences of the value `v` to the counter. The updated count for `v` will be
    /// returned.
    pub fn add_count(&mut self, v: T, n: usize) -> usize {
        if n == 0 {
            *self.counters.get(&v).unwrap_or(&0)
        } else {
            let count = self.counters.entry(v).or_default();
            *count = count.saturating_add(n);
            *count
        }
    }

    /// Remove one occurrence of the value `v` from the counter. The updated count for `v` will be
    /// returned. If the count for `v` drops to `0` it will be removed from the counter.
    pub fn sub<Q>(&mut self, v: &Q) -> Option<usize>
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.sub_count(v, 1)
    }

    /// Remove `n` occurrences of the value `v` from the counter. The updated count for `v` will be
    /// returned. If the count for `v` drops to `0` it will be removed from the counter.
    pub fn sub_count<Q>(&mut self, v: &Q, n: usize) -> Option<usize>
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let mut result: Option<usize> = None;

        if let Some(count) = self.counters.get_mut(v) {
            *count = count.saturating_sub(n);
            result = Some(*count);
        }

        if let Some(&0) = result.as_ref() {
            self.counters.remove(v);
        }

        result
    }

    /// Remove the value `v` from the counter, and return the count for `v` if it was tracked by the
    /// counter.
    pub fn remove<Q>(&mut self, v: &Q) -> Option<usize>
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        match self.counters.remove(v) {
            Some(count) if count > 0 => Some(count),
            _ => None,
        }
    }

    /// Get the count for value `v`, or return zero if the value was not present in the counter.
    pub fn get<Q>(&self, v: &Q) -> usize
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        *self.counters.get(v).unwrap_or(&0)
    }

    /// Check if the value `v` was added to the counter.
    pub fn contains<Q>(&self, v: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.counters.contains_key(v)
    }
}

impl<T> Default for Counter<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> FromIterator<T> for Counter<T>
where
    T: Hash + Eq,
{
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut counter = Counter::new();

        for x in iter {
            counter.add(x);
        }

        counter
    }
}

impl<T> Extend<T> for Counter<T>
where
    T: Hash + Eq,
{
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for x in iter {
            self.add(x);
        }
    }
}

impl<T> PartialEq for Counter<T>
where
    T: Hash + Eq,
{
    fn eq(&self, other: &Self) -> bool {
        self.counters == other.counters
    }
}

impl<T> Eq for Counter<T> where T: Hash + Eq {}

// Iterator suppport for counter
pub struct Iter<'a, T> {
    inner: hash_map::Iter<'a, T, usize>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = (&'a T, usize);

    fn next(&mut self) -> Option<Self::Item> {
        self.inner.next().map(|(k, v)| (k, *v))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

impl<T> ExactSizeIterator for Iter<'_, T> {}
impl<T> std::iter::FusedIterator for Iter<'_, T> {}

impl<'a, T> IntoIterator for &'a Counter<T> {
    type Item = (&'a T, usize);
    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
