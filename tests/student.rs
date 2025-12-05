use std::collections::HashMap;

use homework4::*;

#[test]
fn student_test_fib() {
    // tests a much larger number
    let f40 = fib(40);
    assert_eq!(f40.len(), 40);
    assert_eq!(f40.last(), Some(&63_245_986));
}

#[test]
fn student_test_is_palindrome() {
    // Palindrome with 4 digits
    assert!(is_palindrome(4004));

    // Large palindrome
    assert!(is_palindrome(2147447412));
}

#[test]
fn student_test_nthmax() {
    // Array with negative numbers
    let neg_arr = [-5, -1, -10, -2];
    assert_eq!(nthmax(0, &neg_arr), Some(-1));
    assert_eq!(nthmax(3, &neg_arr), Some(-10));
    
    // Array with all identical elements
    let all_same = [7, 7, 7, 7];
    assert_eq!(nthmax(0, &all_same), Some(7));
    assert_eq!(nthmax(3, &all_same), Some(7));
    assert_eq!(nthmax(4, &all_same), None);
}

#[test]
fn student_test_freq() {
    // String with all same characters
    assert_eq!(freq("zzzzzzz"), "z");

    // String with no ties, but alternating patterns
    assert_eq!(freq("abababac"), "a");
}

#[test]
fn student_test_zip_hash() {
    // Duplicate keys
    let keys = vec!["a".to_string(), "a".to_string()];
    let vals = vec!["val1".to_string(), "val2".to_string()];
    
    let map = zip_hash(&keys, &vals).unwrap();
    assert_eq!(map.len(), 1); // Should only have one entry for "a"
    assert_eq!(map.get("a"), Some(&"val2".to_string()));
}

#[test]
fn student_test_hash_to_array() {
    // Sorting check with keys sharing prefixes
    let mut map = HashMap::new();
    map.insert("apple".to_string(), "red".to_string());
    map.insert("app".to_string(), "code".to_string());
    map.insert("apply".to_string(), "job".to_string());

    let res = hash_to_array(&map);
    
    // "app" < "apple" < "apply"
    assert_eq!(res[0].0, "app");
    assert_eq!(res[1].0, "apple");
    assert_eq!(res[2].0, "apply");
}

#[test]
fn student_test_phonebook_edge_cases() {
    let mut pb = PhoneBook::new();

    // 1. Validate strict NNN-NNN-NNNN format
    // Contains letters
    assert_eq!(pb.add("A".into(), "123-456-789a".into(), true), false);
    // Wrong separators
    assert_eq!(pb.add("B".into(), "123.456.7890".into(), true), false);
}

