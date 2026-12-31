impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        // set 2 20 4 10 3 5
        // iter 0  num 2 count 1
        // iter 1 num 3 count 2
        // iter 2 num 4 count 3
        // iter 3 num 5 count 4
        if nums.len() == 0 {
            return 0
        }
        let num_set: HashSet<i32> = nums.iter().copied().collect();
        let mut maxcount = 0;
        for val in &num_set {
            if num_set.contains(&(val - 1)) {
                continue;
            }
            let mut current = *val;
            let mut count = 1;
            while num_set.contains(&(current + 1)) {
                current += 1;
                count += 1;
            }
            if count > maxcount {
                maxcount = count;
            }
        }
        maxcount
    }
}
