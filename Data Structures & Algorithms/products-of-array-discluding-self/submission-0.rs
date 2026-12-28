impl Solution {
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        let total: i32 = nums.iter().product();
        if total == 0 {
            let zero_count = nums.iter().filter(|&&x| x == 0).count();
            if zero_count > 1 {
                return vec![0; nums.len()];
            }
            let zero_idx = nums.iter().position(|&x| x == 0).unwrap();
            let mut ans = vec![0; nums.len()];
            ans[zero_idx] = nums.iter().filter(|&&x| x != 0).product();
            return ans;
        }
        nums.iter().map(|&x| total / x).collect()
    }
}
