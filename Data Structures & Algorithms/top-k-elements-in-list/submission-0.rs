use std::collections::{BinaryHeap, HashMap};

impl Solution {
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        // create a frequency counter
        let mut counts = HashMap::new();
        for num in nums {
            *counts.entry(num).or_insert(0) += 1;
        }

        let k = k as usize;
        let mut heap = BinaryHeap::new();

        for (num, freq) in counts {
            heap.push(Reverse((freq,num)));
            if heap.len() > k {
                heap.pop();
            }
        }
        heap.into_iter().map(|Reverse((_, num))| num).collect()

    }
}
