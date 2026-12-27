use std::collections::HashMap;

impl Solution {
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        // create a frequency counter
        let mut counts = HashMap::new();
        let n = nums.len();
        for num in nums {
            *counts.entry(num).or_insert(0) += 1;
        }
        // create a bucket sort
        let mut buckets: Vec<Vec<i32>> = vec![Vec::new(); n + 1];
        for (num, freq) in counts {
            buckets[freq].push(num);
        }
        // pick the k most frequent items
        let k = k as usize;
        let mut result: Vec<i32> = Vec::with_capacity(k);
        for bucket in buckets.into_iter().rev() {
            for num in bucket {
                result.push(num);
                if result.len() == k {
                    return result;
                }
            }
        }
        result

    }
}
