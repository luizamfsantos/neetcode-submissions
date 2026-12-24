impl Solution {
    pub fn is_anagram(s: String, t: String) -> bool {
        if s.len() != t.len() {
            return false
        }
        let mut char_count = [0i32; 26];
        for (c1, c2) in s.bytes().zip(t.bytes()) {
            char_count[(c1 - b'a') as usize] += 1;
            char_count[(c2 - b'a') as usize] -= 1;
        }
        char_count.iter().all(|&count| count == 0)
    }
}
