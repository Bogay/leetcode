struct Solution;

use std::{
    collections::{hash_map::DefaultHasher, HashMap},
    hash::{Hash, Hasher},
};

impl Solution {
    fn key(s: &str) -> u64 {
        let mut h = DefaultHasher::new();
        let mut ss = s.to_string().into_bytes();
        ss.sort_unstable();
        ss.hash(&mut h);
        h.finish()
    }

    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut m = HashMap::<u64, Vec<String>>::new();
        for s in strs {
            m.entry(Self::key(&s)).or_default().push(s);
        }
        m.into_values().collect()
    }
}

fn main() {}
