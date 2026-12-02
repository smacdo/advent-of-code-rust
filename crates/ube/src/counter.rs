use std::{collections::HashMap, hash::Hash};

#[cfg(test)]
mod tests;

/// A collection that counts the number of times specific values are added to the counter.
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
}

impl<T> Counter<T> {
    /// Clear all values from the counter.
    pub fn clear(&mut self) {
        self.counters.clear();
    }

    /// Return a iterator that iterates over the values in the counter.
    pub fn elements(&self) -> impl Iterator<Item = &T> {
        self.counters.keys()
    }

    /// Get the sum of all value counts in the counter.
    pub fn total(&self) -> usize {
        self.counters.values().sum()
    }
}

impl<T> Counter<T>
where
    T: Clone,
{
    /// Get a vector of the most common values seen by the counter, sorted in descending order.
    pub fn most_common(&self) -> Vec<(&T, usize)> {
        let mut elements = self
            .counters
            .iter()
            .map(|(k, v)| (k, *v))
            .collect::<Vec<_>>();
        elements.sort_by_key(|a| std::cmp::Reverse(a.1));
        elements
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
        if n > 0 {
            let count = self.counters.entry(v).or_default();
            *count = count.saturating_add(n);
            *count
        } else {
            0
        }
    }

    /// Remove one occurrence of the value `v` from the counter. The updated count for `v` will be
    /// returned. If the count for `v` drops to `0` it will be removed from the counter.
    pub fn sub(&mut self, v: &T) -> Option<usize> {
        self.subtract_count(v, 1)
    }

    /// Remove `n` occurrences of the value `v` from the counter. The updated count for `v` will be
    /// returned. If the count for `v` drops to `0` it will be removed from the counter.
    pub fn subtract_count(&mut self, v: &T, n: usize) -> Option<usize> {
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
    pub fn remove(&mut self, v: &T) -> Option<usize> {
        match self.counters.remove(v) {
            Some(count) if count > 0 => Some(count),
            _ => None,
        }
    }

    /// Get the count for value `v`, or return zero if the value was not present in the counter.
    ///
    /// This method does not distinguish between a value not being added to the counter, and callers
    /// that reduced a value's count to zero.
    pub fn get(&self, v: &T) -> usize {
        *self.counters.get(v).unwrap_or(&0)
    }

    /// Check if the value `v` was added to the counter.
    pub fn exists(&self, v: &T) -> bool {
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
