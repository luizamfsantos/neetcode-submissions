use std::collections::HashMap;

impl Solution {
    pub fn is_anagram(s: String, t: String) -> bool {
        if s.len() != t.len() {
            return false
        }
        let mut char_count = HashMap::new();
        for (c1, c2) in s.chars().zip(t.chars()) {
            *char_count.entry(c1).or_insert(0) += 1;
            *char_count.entry(c2).or_insert(0) -= 1;
        }
        char_count.into_values().all(|count| count == 0)
    }
}
