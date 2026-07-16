#[allow(unused_imports)]
use utils::Runable;

use crate::Solution;

// problem: https://leetcode.com/problems/ongest-consecutive-sequence/
impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        let sorted = nums.clone().sort();
        dbg!(sorted);

        *nums.get(1).unwrap()
    }
}

impl Runable for Solution {
    fn run() {
        assert_eq!(Self::longest_consecutive([100, 4, 200, 1, 3, 2].into()), 4);

        assert_eq!(
            Self::longest_consecutive([0, 3, 7, 2, 5, 8, 4, 6, 0, 1].into()),
            9
        );

        assert_eq!(Self::longest_consecutive([1, 0, 1, 2].into()), 3);
    }
}
