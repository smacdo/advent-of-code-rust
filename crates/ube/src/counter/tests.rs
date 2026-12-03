use super::*;

fn sorted<T: Ord>(iter: impl Iterator<Item = T>) -> Vec<T> {
    let mut v: Vec<T> = iter.collect();
    v.sort();
    v
}

fn string_counter() -> Counter<String> {
    ["red", "blue", "red"]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

// --- construction ---

#[test]
fn new_counter_is_empty() {
    let c: Counter<char> = Counter::new();

    assert!(c.is_empty());
    assert_eq!(c.len(), 0);
    assert_eq!(c.total(), 0);
}

#[test]
fn from_iter_counts_duplicates() {
    let c: Counter<char> = "abracadabra".chars().collect();

    assert_eq!(c.get(&'a'), 5);
    assert_eq!(c.get(&'b'), 2);
    assert_eq!(c.get(&'r'), 2);
    assert_eq!(c.get(&'c'), 1);
    assert_eq!(c.get(&'d'), 1);
    assert_eq!(c.total(), 11);
}

#[test]
fn from_empty_iter_is_empty() {
    let c: Counter<char> = std::iter::empty().collect();

    assert!(c.is_empty());
}

#[test]
fn extend_adds_to_existing_counts() {
    let mut c: Counter<char> = "aab".chars().collect();

    c.extend("abc".chars());

    assert_eq!(c.get(&'a'), 3);
    assert_eq!(c.get(&'b'), 2);
    assert_eq!(c.get(&'c'), 1);
}

// --- add / add_count ---

#[test]
fn add_returns_updated_count() {
    let mut c: Counter<&str> = Counter::new();

    assert_eq!(c.add("x"), 1);
    assert_eq!(c.add("x"), 2);
    assert_eq!(c.add("y"), 1);
    assert_eq!(c.add("x"), 3);
}

#[test]
fn add_count_returns_updated_count() {
    let mut c: Counter<&str> = Counter::new();

    assert_eq!(c.add_count("x", 4), 4);
    assert_eq!(c.add_count("x", 3), 7);
    assert_eq!(c.get(&"x"), 7);
}

#[test]
fn add_count_zero_for_missing_value_does_not_insert() {
    let mut c: Counter<&str> = Counter::new();

    let result = c.add_count("x", 0);

    assert_eq!(result, 0);
    assert!(c.is_empty());
}

#[test]
fn add_count_zero_for_existing_value_returns_current_count() {
    let mut c: Counter<&str> = Counter::new();
    c.add_count("x", 5);

    let result = c.add_count("x", 0);

    assert_eq!(result, 5);
    assert_eq!(c.get(&"x"), 5);
}

#[test]
fn add_count_saturates_at_usize_max() {
    let mut c: Counter<&str> = Counter::new();
    c.add_count("x", usize::MAX - 1);

    let result = c.add_count("x", 10);

    assert_eq!(result, usize::MAX);
    assert_eq!(c.get(&"x"), usize::MAX);
}

// --- sub / sub_count ---

#[test]
fn sub_decrements_and_returns_updated_count() {
    let mut c: Counter<&str> = Counter::new();
    c.add_count("x", 3);

    assert_eq!(c.sub(&"x"), Some(2));
    assert_eq!(c.get(&"x"), 2);
}

#[test]
fn sub_missing_value_returns_none() {
    let mut c: Counter<&str> = Counter::new();

    let result = c.sub(&"x");

    assert_eq!(result, None);
}

#[test]
fn sub_to_zero_removes_value() {
    let mut c: Counter<&str> = Counter::new();
    c.add("x");

    let result = c.sub(&"x");

    assert_eq!(result, Some(0));
    assert!(!c.contains(&"x"));
    assert!(c.is_empty());
}

#[test]
fn sub_count_one_less_than_count_keeps_value() {
    let mut c: Counter<&str> = Counter::new();
    c.add_count("x", 4);

    let result = c.sub_count(&"x", 3);

    assert_eq!(result, Some(1));
    assert!(c.contains(&"x"));
}

#[test]
fn sub_count_more_than_count_saturates_and_removes() {
    let mut c: Counter<&str> = Counter::new();
    c.add_count("x", 2);

    let result = c.sub_count(&"x", 100);

    assert_eq!(result, Some(0));
    assert!(!c.contains(&"x"));
}

#[test]
fn sub_count_zero_leaves_count_unchanged() {
    let mut c: Counter<&str> = Counter::new();
    c.add_count("x", 2);

    let result = c.sub_count(&"x", 0);

    assert_eq!(result, Some(2));
    assert_eq!(c.get(&"x"), 2);
}

// --- remove ---

#[test]
fn remove_returns_count_and_deletes_value() {
    let mut c: Counter<&str> = Counter::new();
    c.add_count("x", 7);
    c.add("y");

    let result = c.remove(&"x");

    assert_eq!(result, Some(7));
    assert!(!c.contains(&"x"));
    assert_eq!(c.get(&"y"), 1);
}

#[test]
fn remove_missing_value_returns_none() {
    let mut c: Counter<&str> = Counter::new();

    let result = c.remove(&"x");

    assert_eq!(result, None);
}

// --- get / len / total / clear ---

#[test]
fn get_missing_value_returns_zero() {
    let c: Counter<&str> = Counter::new();

    assert_eq!(c.get(&"missing"), 0);
}

#[test]
fn len_counts_distinct_values_not_occurrences() {
    let c: Counter<char> = "mississippi".chars().collect();

    assert_eq!(c.len(), 4);
    assert!(!c.is_empty());
}

#[test]
fn total_sums_all_counts() {
    let mut c: Counter<&str> = Counter::new();
    c.add_count("x", 3);
    c.add_count("y", 4);
    c.add("z");

    assert_eq!(c.total(), 8);
}

#[test]
fn clear_removes_everything() {
    let mut c: Counter<char> = "hello".chars().collect();

    c.clear();

    assert!(c.is_empty());
    assert_eq!(c.total(), 0);
}

#[test]
fn keys_yields_each_distinct_value_once() {
    let c: Counter<char> = "mississippi".chars().collect();

    let keys = sorted(c.keys().copied());

    assert_eq!(keys, vec!['i', 'm', 'p', 's']);
}

// --- most_common ---

#[test]
fn most_common_single_element() {
    let c: Counter<char> = "zzz".chars().collect();

    assert_eq!(c.most_common(), vec![(&'z', 3)]);
}

#[test]
fn most_common_sorted_descending_by_count() {
    let mut c: Counter<&str> = Counter::new();
    c.add_count("low", 1);
    c.add_count("high", 10);
    c.add_count("mid", 5);

    let result = c.most_common();

    assert_eq!(result, vec![(&"high", 10), (&"mid", 5), (&"low", 1)]);
}

#[test]
fn most_common_with_ties_contains_all_tied_values() {
    let mut c: Counter<&str> = Counter::new();
    c.add_count("a", 2);
    c.add_count("b", 2);
    c.add_count("c", 1);

    let result = c.most_common();

    // Tie order is unspecified, so check the tied pair as a set.
    assert_eq!(
        sorted(result[..2].iter().copied()),
        vec![(&"a", 2), (&"b", 2)]
    );
    assert_eq!(result[2..], [(&"c", 1)]);
}

// --- equality / clone ---

#[test]
fn counters_with_same_counts_are_equal_regardless_of_insert_order() {
    let a: Counter<char> = "abcab".chars().collect();
    let b: Counter<char> = "bbaac".chars().collect();

    assert_eq!(a, b);
}

#[test]
fn counters_with_different_counts_are_not_equal() {
    let a: Counter<char> = "aab".chars().collect();
    let b: Counter<char> = "abb".chars().collect();

    assert_ne!(a, b);
}

#[test]
fn new_and_default_counters_are_equal() {
    let a: Counter<char> = Counter::new();
    let b: Counter<char> = Default::default();

    assert_eq!(a, b);
}

#[test]
fn counter_implements_eq() {
    fn assert_eq_impl<E: Eq>(_: &E) {}
    let c: Counter<char> = Counter::new();

    assert_eq_impl(&c);
}

#[test]
fn clone_is_independent_of_original() {
    let original: Counter<char> = "aab".chars().collect();
    let mut copy = original.clone();

    copy.add('a');
    copy.remove(&'b');

    assert_eq!(original.get(&'a'), 2);
    assert_eq!(original.get(&'b'), 1);
    assert_eq!(copy.get(&'a'), 3);
    assert_eq!(copy.get(&'b'), 0);
}

// --- borrowed lookups with owned keys ---

#[test]
fn get_accepts_str_for_string_keys() {
    let c = string_counter();

    assert_eq!(c.get("red"), 2);
    assert_eq!(c.get("green"), 0);
}

#[test]
fn contains_accepts_str_for_string_keys() {
    let c = string_counter();

    assert!(c.contains("blue"));
    assert!(!c.contains("green"));
}

#[test]
fn sub_accepts_str_for_string_keys() {
    let mut c = string_counter();

    let result = c.sub("red");

    assert_eq!(result, Some(1));
}

#[test]
fn sub_count_accepts_str_for_string_keys() {
    let mut c = string_counter();

    let result = c.sub_count("red", 2);

    assert_eq!(result, Some(0));
}

#[test]
fn remove_accepts_str_for_string_keys() {
    let mut c = string_counter();

    let result = c.remove("red");

    assert_eq!(result, Some(2));
}

// --- iter / IntoIterator ---

#[test]
fn iter_on_empty_counter_yields_nothing() {
    let c: Counter<char> = Counter::new();

    assert_eq!(c.iter().next(), None);
}

#[test]
fn iter_yields_every_value_with_its_count() {
    let c: Counter<char> = "mississippi".chars().collect();

    let entries = sorted(c.iter());

    assert_eq!(entries, vec![(&'i', 4), (&'m', 1), (&'p', 2), (&'s', 4)]);
}

#[test]
fn iter_size_hint_is_exact() {
    let c: Counter<char> = "mississippi".chars().collect();

    let iter = c.iter();

    assert_eq!(iter.size_hint(), (4, Some(4)));
}

#[test]
fn iter_len_decreases_as_items_are_consumed() {
    let c: Counter<char> = "abc".chars().collect();
    let mut iter = c.iter();

    iter.next();

    assert_eq!(iter.len(), 2);
}

#[test]
fn iter_implements_fused_iterator() {
    fn assert_fused<I: std::iter::FusedIterator>(_: &I) {}
    let c: Counter<char> = Counter::new();

    assert_fused(&c.iter());
}

#[test]
fn for_loop_over_counter_reference() {
    let c: Counter<char> = "aab".chars().collect();
    let mut entries = Vec::new();

    for (v, n) in &c {
        entries.push((*v, n));
    }
    entries.sort();

    assert_eq!(entries, vec![('a', 2), ('b', 1)]);
}
