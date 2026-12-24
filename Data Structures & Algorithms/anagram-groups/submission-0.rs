use std::collections::HashMap;

impl Solution {
    pub fn calculate_frequencies(string: &String) -> [i32; 26] {
        let mut freq = [0i32; 26];
        for char in string.bytes() {
            freq[(char - b'a') as usize] += 1
        }
        freq
    }
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut groups: HashMap<[i32;26], Vec<String>> = HashMap::new();
        for word in strs {
            let word_freq = Self::calculate_frequencies(&word);
            groups.entry(word_freq).or_default().push(word);
        }

        groups.into_values().collect()
    }
}
