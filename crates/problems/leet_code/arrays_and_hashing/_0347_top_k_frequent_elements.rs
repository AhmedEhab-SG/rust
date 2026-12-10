use std::collections::HashMap;

struct Solution;

// problem: https://leetcode.com/problems/top-k-frequent-elements/
impl Solution {
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let mut num_map: HashMap<i32, i32> = HashMap::with_capacity(nums.len());

        for num in nums {
            // num_map
            //     .entry(num)
            //     .and_modify(|counter| counter += 1)
            //     .or_insert(0);
            *num_map.entry(num).or_insert(0) += 1;
        }

        let mut result: Vec<_> = num_map.into_iter().collect();

        result.sort_by(|a, b| b.1.cmp(&a.1));

        result
            .iter()
            .take(k as usize)
            .map(|v| v.0)
            .collect::<Vec<i32>>()
    }
}

fn main() {
    assert_eq!(
        Solution::top_k_frequent(vec![1, 1, 1, 2, 2, 3], 2),
        vec![1, 2]
    );

    assert_eq!(Solution::top_k_frequent(vec![1], 1), vec![1]);

    assert_eq!(
        Solution::top_k_frequent(vec![1, 2, 1, 2, 1, 2, 3, 1, 3, 2], 2),
        vec![1, 2]
    );
}
