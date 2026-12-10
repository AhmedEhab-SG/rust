use std::collections::HashSet;

struct Solution;

// problem: https://leetcode.com/problems/longest-consecutive-sequence/
impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        let num_set: HashSet<_> = nums.into_iter().collect();

        let mut longest = 0;

        for &num in &num_set {
            if !num_set.contains(&(num - 1)) {
                let count = (num..).take_while(|n| num_set.contains(n)).count();
                longest = longest.max(count);
            }
        }

        longest as i32
    }
}

fn main() {
    assert_eq!(
        Solution::longest_consecutive([100, 4, 200, 1, 3, 2].into()),
        4
    );

    assert_eq!(
        Solution::longest_consecutive([0, 3, 7, 2, 5, 8, 4, 6, 0, 1].into()),
        9
    );

    assert_eq!(Solution::longest_consecutive([1, 0, 1, 2].into()), 3);
}
