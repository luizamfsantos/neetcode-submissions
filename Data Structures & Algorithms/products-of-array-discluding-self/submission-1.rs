impl Solution {
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        let n = nums.len();
        let mut total: i32 = 1;
        let mut zero_count = 0;
        let mut zero_idx = 0;

        for (i, &x) in nums.iter().enumerate() {
            if x == 0 {
                zero_count += 1;
                zero_idx = i;
            } else {
                total *= x;
            }
        }

        let mut ans = vec![0; n];
        if zero_count > 1 {
            return ans;
        }
        if zero_count == 1 {
            ans[zero_idx] = total;
            return ans;
        }
        for (i, &x) in nums.iter().enumerate() {
            ans[i] = total / x;
        }
        ans
    }
}
