impl Solution {
    pub fn has_duplicate(nums: Vec<i32>) -> bool {
        let mut seen: Vec<i32> = Vec::new();
        for num in nums {
            if seen.contains(&num) {
                return true;
            }
            seen.push(num);
        }
        return false
    }
}
