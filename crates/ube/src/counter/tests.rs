use super::*;

fn sorted<T: Ord + Clone>(iter: impl Iterator<Item = T>) -> Vec<T> {
    let mut v: Vec<T> = iter.collect();
    v.sort();
    v
}

// --- construction ---

#[test]
fn new_counter_is_empty() {
    let c: Counter<char> = Counter::new();

    assert_eq!(c.total(), 0);
    assert_eq!(c.keys().count(), 0);
    assert!(c.most_common().is_empty());
}

#[test]
fn default_counter_is_empty() {
    let c: Counter<char> = Default::default();

    assert_eq!(c.total(), 0);
    assert_eq!(c.keys().count(), 0);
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

    assert_eq!(c.total(), 0);
    assert_eq!(c.keys().count(), 0);
}

#[test]
fn extend_adds_to_existing_counts() {
    let mut c: Counter<char> = "aab".chars().collect();

    c.extend("abc".chars());

    assert_eq!(c.get(&'a'), 3);
    assert_eq!(c.get(&'b'), 2);
    assert_eq!(c.get(&'c'), 1);
    assert_eq!(c.total(), 6);
}

#[test]
fn extend_with_empty_iter_changes_nothing() {
    let mut c: Counter<char> = "aab".chars().collect();

    c.extend(std::iter::empty());

    assert_eq!(c.get(&'a'), 2);
    assert_eq!(c.get(&'b'), 1);
    assert_eq!(c.total(), 3);
}

// --- add / add_count ---

#[test]
fn count_elements() {
    let mut c: Counter<char> = Default::default();
    assert_eq!(c.get(&'a'), 0);
    assert_eq!(c.get(&'b'), 0);

    c.add('a');
    assert_eq!(c.get(&'a'), 1);
    assert_eq!(c.get(&'b'), 0);

    c.add('a');
    assert_eq!(c.get(&'a'), 2);
    assert_eq!(c.get(&'b'), 0);
}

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
    assert!(!c.contains(&"x"));
    assert_eq!(c.keys().count(), 0);
}

#[test]
fn add_count_zero_for_existing_value_returns_current_count() {
    let mut c: Counter<&str> = Counter::new();
    c.add_count("x", 5);

    let result = c.add_count("x", 0);

    assert_eq!(result, 5, "doc says the updated count for `v` is returned");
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

#[test]
fn add_at_usize_max_stays_at_max() {
    let mut c: Counter<&str> = Counter::new();
    c.add_count("x", usize::MAX);

    let result = c.add("x");

    assert_eq!(result, usize::MAX);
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
    assert!(!c.contains(&"x"));
}

#[test]
fn sub_to_zero_removes_value() {
    let mut c: Counter<&str> = Counter::new();
    c.add("x");

    let result = c.sub(&"x");

    assert_eq!(result, Some(0));
    assert!(!c.contains(&"x"));
    assert_eq!(c.keys().count(), 0);
}

#[test]
fn sub_after_removal_returns_none() {
    let mut c: Counter<&str> = Counter::new();
    c.add("x");
    c.sub(&"x");

    let result = c.sub(&"x");

    assert_eq!(result, None);
}

#[test]
fn sub_count_exact_amount_removes_value() {
    let mut c: Counter<&str> = Counter::new();
    c.add_count("x", 4);

    let result = c.sub_count(&"x", 4);

    assert_eq!(result, Some(0));
    assert!(!c.contains(&"x"));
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
    assert_eq!(c.get(&"x"), 0);
}

#[test]
fn sub_count_zero_leaves_count_unchanged() {
    let mut c: Counter<&str> = Counter::new();
    c.add_count("x", 2);

    let result = c.sub_count(&"x", 0);

    assert_eq!(result, Some(2));
    assert_eq!(c.get(&"x"), 2);
}

#[test]
fn sub_count_missing_value_returns_none() {
    let mut c: Counter<&str> = Counter::new();

    let result = c.sub_count(&"x", 5);

    assert_eq!(result, None);
}

#[test]
fn subtract_does_not_affect_other_values() {
    let mut c: Counter<&str> = Counter::new();
    c.add_count("x", 2);
    c.add_count("y", 3);

    c.sub_count(&"x", 2);

    assert_eq!(c.get(&"y"), 3);
    assert_eq!(c.total(), 3);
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

#[test]
fn remove_twice_returns_none_second_time() {
    let mut c: Counter<&str> = Counter::new();
    c.add("x");
    c.remove(&"x");

    let result = c.remove(&"x");

    assert_eq!(result, None);
}

#[test]
fn remove_after_subtracting_to_zero_returns_none() {
    let mut c: Counter<&str> = Counter::new();
    c.add("x");
    c.sub(&"x");

    let result = c.remove(&"x");

    assert_eq!(result, None);
}

// --- get / contains ---

#[test]
fn get_missing_value_returns_zero() {
    let c: Counter<&str> = Counter::new();

    assert_eq!(c.get(&"missing"), 0);
}

#[test]
fn get_does_not_insert() {
    let c: Counter<&str> = Counter::new();

    c.get(&"x");

    assert!(!c.contains(&"x"));
}

#[test]
fn contains_tracks_presence() {
    let mut c: Counter<&str> = Counter::new();
    assert!(!c.contains(&"x"));

    c.add("x");
    assert!(c.contains(&"x"));

    c.remove(&"x");
    assert!(!c.contains(&"x"));
}

// --- clear / keys / total ---

#[test]
fn clear_removes_everything() {
    let mut c: Counter<char> = "hello".chars().collect();

    c.clear();

    assert_eq!(c.total(), 0);
    assert_eq!(c.keys().count(), 0);
    assert!(!c.contains(&'l'));
}

#[test]
fn counter_is_usable_after_clear() {
    let mut c: Counter<char> = "hello".chars().collect();
    c.clear();

    let result = c.add('l');

    assert_eq!(result, 1);
    assert_eq!(c.total(), 1);
}

#[test]
fn keys_yields_each_distinct_value_once() {
    let c: Counter<char> = "mississippi".chars().collect();

    let keys = sorted(c.keys().copied());

    assert_eq!(keys, vec!['i', 'm', 'p', 's']);
}

#[test]
fn keys_excludes_values_subtracted_to_zero() {
    let mut c: Counter<char> = "aab".chars().collect();
    c.sub(&'b');

    let keys = sorted(c.keys().copied());

    assert_eq!(keys, vec!['a']);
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
fn total_reflects_subtraction_and_removal() {
    let mut c: Counter<&str> = Counter::new();
    c.add_count("x", 3);
    c.add_count("y", 4);

    c.sub_count(&"x", 1);
    c.remove(&"y");

    assert_eq!(c.total(), 2);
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

    // Tie order is unspecified, so only check positions and membership.
    assert_eq!(result.len(), 3);
    assert_eq!(result[0].1, 2);
    assert_eq!(result[1].1, 2);
    assert_eq!(result[2], (&"c", 1));
    assert_eq!(
        sorted([result[0].0, result[1].0].into_iter()),
        vec![&"a", &"b"]
    );
}

#[test]
fn most_common_excludes_removed_values() {
    let mut c: Counter<&str> = Counter::new();
    c.add_count("a", 3);
    c.add_count("b", 2);
    c.sub_count(&"a", 3);

    assert_eq!(c.most_common(), vec![(&"b", 2)]);
}

// --- len / is_empty ---

#[test]
fn len_counts_distinct_values_not_occurrences() {
    let c: Counter<char> = "mississippi".chars().collect();

    assert_eq!(c.len(), 4);
    assert!(!c.is_empty());
}

#[test]
fn len_of_new_counter_is_zero() {
    let c: Counter<char> = Counter::new();

    assert_eq!(c.len(), 0);
    assert!(c.is_empty());
}

#[test]
fn len_unchanged_by_adding_existing_value() {
    let mut c: Counter<char> = "ab".chars().collect();

    c.add_count('a', 10);

    assert_eq!(c.len(), 2);
}

#[test]
fn len_drops_when_value_subtracted_to_zero() {
    let mut c: Counter<char> = "aab".chars().collect();

    c.sub(&'b');

    assert_eq!(c.len(), 1);
}

#[test]
fn is_empty_after_last_value_subtracted_to_zero() {
    let mut c: Counter<char> = Counter::new();
    c.add('a');

    c.sub(&'a');

    assert!(c.is_empty());
}

#[test]
fn is_empty_after_clear() {
    let mut c: Counter<char> = "hello".chars().collect();

    c.clear();

    assert!(c.is_empty());
}

#[test]
fn add_count_zero_does_not_change_len() {
    let mut c: Counter<char> = Counter::new();

    c.add_count('a', 0);

    assert!(c.is_empty());
}

// --- derived traits ---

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
fn counter_subtracted_to_zero_equals_counter_never_given_value() {
    let mut a: Counter<char> = "ab".chars().collect();
    a.sub(&'b');
    let b: Counter<char> = "a".chars().collect();

    assert_eq!(a, b);
}

#[test]
fn empty_counters_are_equal() {
    let a: Counter<char> = Counter::new();
    let b: Counter<char> = Default::default();

    assert_eq!(a, b);
}

#[test]
fn counter_implements_eq() {
    fn assert_eq_impl<E: Eq>(_: &E) {}
    let c: Counter<char> = "aab".chars().collect();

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

#[test]
fn debug_output_includes_values_and_counts() {
    let mut c: Counter<&str> = Counter::new();
    c.add_count("apple", 3);

    let debug = format!("{c:?}");

    assert!(debug.contains("Counter"), "got: {debug}");
    assert!(debug.contains("\"apple\": 3"), "got: {debug}");
}

// --- borrowed lookups with owned keys ---

fn string_counter() -> Counter<String> {
    ["red", "blue", "red"]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[test]
fn get_accepts_str_for_string_keys() {
    let c = string_counter();

    assert_eq!(c.get("red"), 2);
    assert_eq!(c.get("blue"), 1);
    assert_eq!(c.get("green"), 0);
}

#[test]
fn get_still_accepts_owned_string() {
    let c = string_counter();

    assert_eq!(c.get(&"red".to_string()), 2);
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

    assert_eq!(c.sub("red"), Some(1));
    assert_eq!(c.sub("blue"), Some(0));
    assert_eq!(c.sub("green"), None);
    assert!(!c.contains("blue"));
}

#[test]
fn sub_count_accepts_str_for_string_keys() {
    let mut c = string_counter();

    let result = c.sub_count("red", 2);

    assert_eq!(result, Some(0));
    assert!(!c.contains("red"));
}

#[test]
fn remove_accepts_str_for_string_keys() {
    let mut c = string_counter();

    assert_eq!(c.remove("red"), Some(2));
    assert_eq!(c.remove("red"), None);
    assert_eq!(c.len(), 1);
}

#[test]
fn most_common_with_string_keys() {
    let c = string_counter();

    let result = c.most_common();

    assert_eq!(result.len(), 2);
    assert_eq!(result[0].0, "red");
    assert_eq!(result[0].1, 2);
    assert_eq!(result[1].0, "blue");
    assert_eq!(result[1].1, 1);
}

#[test]
fn get_accepts_slice_for_vec_keys() {
    let c: Counter<Vec<u8>> = [vec![1, 2], vec![1, 2], vec![3]].into_iter().collect();

    assert_eq!(c.get(&[1u8, 2][..]), 2);
    assert_eq!(c.get(&[3u8][..]), 1);
    assert_eq!(c.get(&[9u8][..]), 0);
}
