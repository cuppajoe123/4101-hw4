use std::collections::HashMap;

/// Returns the first `n` Fibonacci numbers.
pub fn fib(_n: u32) -> Vec<u32> {
    if _n == 0 {
        return Vec::new();
    }
    if _n == 1 {
        return vec![0];
    }

    let mut sequence = vec![0, 1];
    for _ in 2.._n {
        let next_val = sequence[sequence.len() - 1] + sequence[sequence.len() - 2];
        sequence.push(next_val);
    }
    sequence
}

/// Returns true if `n` is a palindrome, false otherwise.
pub fn is_palindrome(_n: u32) -> bool {
    let s = _n.to_string();
    let reversed: String = s.chars().rev().collect();
    s == reversed
}

/// Returns the nth largest element in `a`, or None if it does not exist.
pub fn nthmax(_n: usize, _a: &[i32]) -> Option<i32> {
    if _n >= _a.len() {
        return None;
    }
    
    let mut sorted = _a.to_vec();
    // Sort in descending order to easily pick the nth largest (index n)
    sorted.sort_by(|x, y| y.cmp(x));
    
    Some(sorted[_n])
}

/// Returns a one-character String containing the most frequent character in `s`.
pub fn freq(_s: &str) -> String {
    if _s.is_empty() {
        return String::new();
    }

    let mut counts = HashMap::new();
    for c in _s.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }

    // Find the character with the maximum count. 
    // We assume no ties as per instructions.
    let (most_frequent_char, _) = counts
        .iter()
        .max_by_key(|&(_, count)| count)
        .unwrap();

    most_frequent_char.to_string()
}

/// Zips two slices into a HashMap, mapping arr1[i] -> arr2[i].
pub fn zip_hash(
    _arr1: &[String],
    _arr2: &[String],
) -> Option<HashMap<String, String>> {
    if _arr1.len() != _arr2.len() {
        return None;
    }

    let mut map = HashMap::new();
    for (k, v) in _arr1.iter().zip(_arr2.iter()) {
        map.insert(k.clone(), v.clone());
    }
    Some(map)
}

/// Converts a HashMap into a Vec of (key, value) pairs.
pub fn hash_to_array(
    _map: &HashMap<String, String>,
) -> Vec<(String, String)> {
    let mut vec: Vec<(String, String)> = _map
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    vec.sort_by(|a, b| a.0.cmp(&b.0));
    vec
}

// ========================
// Part 2: PhoneBook
// ========================

/// A single phone book entry.
#[derive(Debug, Clone)]
pub struct PhoneEntry {
    pub name: String,
    pub number: String,
    pub is_listed: bool,
}

/// PhoneBook holds name/number pairs and whether each is listed.
#[derive(Debug, Default)]
pub struct PhoneBook {
    // You are free to change this internal representation if you want.
    pub entries: Vec<PhoneEntry>,
}

impl PhoneBook {
    /// Constructor: create an empty PhoneBook.
    pub fn new() -> Self {
        // You may also use `Self::default()`
        PhoneBook {
            entries: Vec::new(),
        }
    }

    /// Attempts to add a new entry.
    ///
    /// Rules:
    /// 1. If the name already exists, return false.
    /// 2. If the number is not in the format NNN-NNN-NNNN, return false.
    /// 3. A number can be unlisted any number of times, but listed at most once.
    ///    - If the number already exists as listed, adding another listed entry
    ///      with the same number must return false.
    ///
    /// Returns true if the entry was successfully added.
    pub fn add(
        &mut self,
        _name: String,
        _number: String,
        _is_listed: bool,
    ) -> bool {
        // Rule 1: If the name already exists, return false.
        if self.entries.iter().any(|e| e.name == _name) {
            return false;
        }

        // Rule 2: If the number is not in the format NNN-NNN-NNNN, return false.
        if !Self::validate_number_format(&_number) {
            return false;
        }

        // Rule 3: A number can be unlisted any number of times, but listed at most once.
        if _is_listed {
            // Check if this number is already associated with a listed entry
            if self.entries.iter().any(|e| e.number == _number && e.is_listed) {
                return false;
            }
        }

        // If all checks pass, add the entry
        self.entries.push(PhoneEntry {
            name: _name,
            number: _number,
            is_listed: _is_listed,
        });
        true
    }

    /// Looks up `name` and returns the number ONLY if the entry is listed.
    ///
    /// Otherwise returns None.
    pub fn lookup(&self, _name: &str) -> Option<String> {
        self.entries
            .iter()
            .find(|e| e.name == _name)
            .filter(|e| e.is_listed)
            .map(|e| e.number.clone())
    }

    /// Looks up `num` and returns the associated name ONLY if the entry is listed.
    ///
    /// Otherwise returns None.
    pub fn lookup_by_num(&self, _num: &str) -> Option<String> {
        self.entries
            .iter()
            .find(|e| e.number == _num && e.is_listed)
            .map(|e| e.name.clone())
    }

    /// Returns all names (listed and unlisted) whose numbers begin with `areacode`.
    pub fn names_by_ac(&self, _areacode: &str) -> Vec<String> {
        self.entries
            .iter()
            .filter(|e| e.number.starts_with(_areacode))
            .map(|e| e.name.clone())
            .collect()
    }

    fn validate_number_format(num: &str) -> bool {
        if num.len() != 12 {
            return false;
        }
        let bytes = num.as_bytes();
        for (i, &byte) in bytes.iter().enumerate() {
            if i == 3 || i == 7 {
                if byte != b'-' {
                    return false;
                }
            } else {
                if !byte.is_ascii_digit() {
                    return false;
                }
            }
        }
        true
    }
}
