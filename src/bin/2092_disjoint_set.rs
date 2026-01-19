struct Solution;

use std::collections::HashSet;

#[derive(Debug)]
struct DisjointSet {
    parent: Vec<usize>,
}

impl DisjointSet {
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
        }
    }

    pub fn add(&mut self, x: usize, y: usize) {
        let x = self.root(x);
        let y = self.root(y);
        self.parent[x] = y;
    }

    pub fn root(&mut self, x: usize) -> usize {
        let p = self.parent[x];
        if p == x {
            return x;
        }

        let rt = self.root(p);
        self.parent[x] = rt;
        rt
    }

    pub fn reset<T: IntoIterator<Item = usize>>(&mut self, nodes: T) {
        let zroot = self.root(0);
        for i in nodes.into_iter() {
            if self.root(i) == zroot {
                continue;
            }

            self.parent[i] = i;
        }
    }
}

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
        let n = n as usize;
        let mut dset = DisjointSet::new(n);
        dset.add(first_person as usize, 0);
        meetings.sort_unstable_by_key(|m| m[2]);

        for (_, m_it) in Self::group_by(&meetings, |m| m[2]) {
            let mut nodes = HashSet::new();
            for m in m_it {
                let (x, y) = (m[0] as usize, m[1] as usize);
                dset.add(x, y);
                nodes.insert(x);
                nodes.insert(y);
            }
            dset.reset(nodes);
        }

        let zroot = dset.root(0);
        (0..n)
            .filter_map(|i| (dset.root(i) == zroot).then_some(i as i32))
            .collect()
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
