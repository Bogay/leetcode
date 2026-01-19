struct Solution;

use std::collections::BinaryHeap;

impl Solution {
    pub fn least_interval(tasks: Vec<char>, n: i32) -> i32 {
        let mut cnt = [0; 26];
        for t in tasks {
            cnt[t as usize - 'A' as usize] += 1;
        }
        let mut cnt = BinaryHeap::from_iter(cnt.into_iter().filter(|x| *x > 0));
        // println!("cnt = {cnt:?}");

        let mut ans = 0;
        let interval = n as usize + 1;
        let mut buf = Vec::with_capacity(interval);
        loop {
            let mut d = interval;
            for t in 0..interval {
                if let Some(c) = cnt.pop() {
                    if c > 1 {
                        buf.push(c - 1);
                    }
                } else {
                    d = t;
                    break;
                }
            }

            if buf.is_empty() && cnt.is_empty() {
                return (ans + d) as i32;
            }

            ans += interval;
            cnt.extend(buf.drain(..));
            // println!("ans = {ans}, cnt = {cnt:?}");
        }
    }
}

fn main() {
    let testcases = [
        (vec!['A', 'A', 'A', 'B', 'B', 'B'], 2, 8),
        (vec!['A', 'C', 'A', 'B', 'D', 'B'], 1, 6),
        (vec!['A', 'A', 'A', 'B', 'B', 'B'], 3, 10),
    ];

    for (tasks, n, answer) in testcases {
        let output = Solution::least_interval(tasks, n);
        assert_eq!(answer, output);
    }
}
