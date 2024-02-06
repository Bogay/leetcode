struct Solution;

use std::cmp::{max, min};

impl Solution {
    pub fn max_alternating_sum(nums: Vec<i32>) -> i64 {
        let mut sub_min = None::<i64>;
        let mut sub_max = None::<i64>;
        let mut plus_min = nums[0] as i64;
        let mut plus_max = nums[0] as i64;

        for num in &nums[1..] {
            let num = *num as i64;
            let _plus_max = [num, plus_max]
                .into_iter()
                .chain(sub_max.map(|x| x + num))
                .max()
                .unwrap();
            let _plus_min = [num, plus_min]
                .into_iter()
                .chain(sub_min.map(|x| x + num))
                .min()
                .unwrap();
            sub_min = match sub_min {
                Some(sub_min) => Some(min(plus_min - num, sub_min)),
                None => Some(plus_min - num),
            };
            sub_max = match sub_max {
                Some(sub_max) => Some(max(plus_max - num, sub_max)),
                None => Some(plus_max - num),
            };
            plus_min = _plus_min;
            plus_max = _plus_max;
        }

        [plus_min, plus_max]
            .into_iter()
            .chain(sub_min)
            .chain(sub_max)
            .max()
            .unwrap()
    }
}

fn main() {
    assert_eq!(7, Solution::max_alternating_sum(vec![4, 2, 5, 3]));
    assert_eq!(8, Solution::max_alternating_sum(vec![5, 6, 7, 8]));
}
