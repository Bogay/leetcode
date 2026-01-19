struct Solution;

use std::collections::{hash_map::Entry, HashMap};

impl Solution {
    pub fn find_cheapest_price(n: i32, flights: Vec<Vec<i32>>, src: i32, dst: i32, k: i32) -> i32 {
        let g = {
            let mut g = HashMap::<usize, HashMap<usize, i32>>::new();
            for f in &flights {
                g.entry(f[0] as usize)
                    .or_default()
                    .insert(f[1] as usize, f[2]);
            }
            g
        };

        let src = src as usize;
        let dst = dst as usize;

        let mut global_min_dis = vec![i32::MAX; n as usize];
        let mut min_dis = vec![(src, 0)];
        for _ in 0..=k {
            let mut new_min_dis = vec![];
            for (i, d) in min_dis.into_iter().rev() {
                if let Some(neighbors) = g.get(&i) {
                    for (&j, &d2) in neighbors {
                        let min_d = d + d2;

                        if global_min_dis[j] <= min_d {
                            continue;
                        }
                        global_min_dis[j] = min_d;

                        new_min_dis.push((j, min_d));
                    }
                }
            }
            min_dis = new_min_dis;
        }

        let ans = global_min_dis[dst];
        if ans == i32::MAX {
            -1
        } else {
            ans
        }
    }
}

fn main() {
    let testcases = [
        (
            (
                4,
                vec![
                    vec![0, 1, 100],
                    vec![1, 2, 100],
                    vec![2, 0, 100],
                    vec![1, 3, 600],
                    vec![2, 3, 200],
                ],
                0,
                3,
                1,
            ),
            700,
        ),
        (
            (
                3,
                vec![vec![0, 1, 100], vec![1, 2, 100], vec![0, 2, 500]],
                0,
                2,
                1,
            ),
            200,
        ),
        (
            (
                3,
                vec![vec![0, 1, 100], vec![1, 2, 100], vec![0, 2, 500]],
                0,
                2,
                0,
            ),
            500,
        ),
    ];

    for ((n, flights, src, dst, k), expected) in testcases {
        let output = Solution::find_cheapest_price(n, flights, src, dst, k);
        assert_eq!(expected, output);
    }
}
