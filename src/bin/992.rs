struct Solution;

use std::collections::{hash_map::Entry, HashMap};

// better approach: https://leetcode.com/problems/subarrays-with-k-different-integers/solutions/4944454/c-sliding-window-o-n
impl Solution {
    pub fn subarrays_with_k_distinct(nums: Vec<i32>, k: i32) -> i32 {
        let n = nums.len();
        let k = k as usize;
        let mut ans = 0;
        let mut upper = HashMap::new();
        let mut l0 = 0;
        let mut lower = HashMap::new();
        let mut l1 = 0;

        for r in 0..n {
            *upper.entry(nums[r]).or_insert(0) += 1;
            while l0 <= r && upper.len() >= k {
                match upper.entry(nums[l0]) {
                    Entry::Occupied(mut e) => {
                        *e.get_mut() -= 1;
                        if *e.get() <= 0 {
                            e.remove();
                        }
                    }
                    Entry::Vacant(_) => unreachable!("{} must be counted before", nums[l0]),
                }
                l0 += 1;
            }

            *lower.entry(nums[r]).or_insert(0) += 1;
            while l1 <= r && lower.len() > k {
                match lower.entry(nums[l1]) {
                    Entry::Occupied(mut e) => {
                        *e.get_mut() -= 1;
                        if *e.get() <= 0 {
                            e.remove();
                        }
                    }
                    Entry::Vacant(_) => unreachable!("{} must be counted before", nums[l1]),
                }
                l1 += 1;
            }

            // println!("{l0} {l1} {r}");

            ans += (l0 - l1) as i32;
        }

        ans
    }
}

fn main() {
    let testcases = [
        (vec![1, 2, 1, 2, 3], 2, 7),
        (vec![1, 2, 1, 3, 4], 3, 3),
        (
            vec![
                3, 10, 5, 10, 7, 7, 6, 8, 10, 9, 4, 6, 8, 5, 2, 3, 10, 6, 9, 7, 6, 3, 2, 7, 1, 10,
                8, 9, 5, 2, 7, 6, 5, 5, 8, 4, 9, 3, 1, 6, 6, 5, 5, 8, 9, 1, 8, 7, 8, 1,
            ],
            3,
            58,
        ),
    ];

    for (nums, k, answer) in testcases {
        let output = Solution::subarrays_with_k_distinct(nums, k);
        assert_eq!(answer, output);
    }
}
