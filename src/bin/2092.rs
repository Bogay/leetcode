struct Solution;

use std::collections::{HashMap, HashSet};

impl Solution {
    fn group_by<'a, T: 'a, K: PartialEq, I: IntoIterator<Item = T> + 'a, F: FnMut(&T) -> K + 'a>(
        it: I,
        mut key_fn: F,
    ) -> impl Iterator<Item = (K, impl Iterator<Item = T>)> + 'a {
        let mut it = it.into_iter();
        let mut prev_el = it.next();

        std::iter::from_fn(move || match prev_el.take() {
            Some(iprev_el) => {
                let key = key_fn(&iprev_el);
                let mut elems = vec![iprev_el];

                prev_el = loop {
                    match it.next() {
                        Some(el) => {
                            if key != key_fn(&el) {
                                break Some(el);
                            }
                            elems.push(el);
                        }
                        None => {
                            break None;
                        }
                    }
                };

                Some((key, elems.into_iter()))
            }
            None => {
                prev_el = None;
                None
            }
        })
    }

    pub fn find_all_people(n: i32, mut meetings: Vec<Vec<i32>>, first_person: i32) -> Vec<i32> {
        let mut has_secret = HashSet::new();
        has_secret.insert(first_person as usize);
        has_secret.insert(0);
        meetings.sort_unstable_by_key(|m| m[2]);

        for (_, m_it) in Self::group_by(&meetings, |m| m[2]) {
            let mut q = HashSet::new();
            let mut edges = HashMap::<usize, HashSet<usize>>::new();
            for m in m_it {
                let x = m[0] as usize;
                let y = m[1] as usize;
                if has_secret.contains(&x) && has_secret.contains(&y) {
                    continue;
                }

                edges.entry(x).or_default().insert(y);
                edges.entry(y).or_default().insert(x);
                if has_secret.contains(&x) {
                    q.insert(x);
                }
                if has_secret.contains(&y) {
                    q.insert(y);
                }
            }

            while !q.is_empty() {
                let mut new_q = HashSet::new();
                for x in q {
                    for &y in edges[&x].iter() {
                        if has_secret.contains(&y) {
                            continue;
                        }

                        has_secret.insert(y);
                        new_q.insert(y);
                    }
                }
                q = new_q;
            }
        }

        has_secret.into_iter().map(|i| i as i32).collect()
    }
}

fn main() {
    let testcases = [
        (
            (6, vec![vec![1, 2, 5], vec![2, 3, 8], vec![1, 5, 10]], 1),
            vec![0, 1, 2, 3, 5],
        ),
        (
            (100000, (0..100000).map(|i| vec![i, 0, 1]).collect(), 1),
            (0..100000).collect(),
        ),
    ];

    for ((n, meetings, first_person), expected) in testcases {
        let mut output = Solution::find_all_people(n, meetings, first_person);
        output.sort();
        assert_eq!(expected, output);
    }
}
