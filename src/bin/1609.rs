struct Solution;

// Definition for a binary tree node.
#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }
}

use std::cell::RefCell;
use std::iter;
use std::rc::Rc;

impl Solution {
    fn level_iter(
        root: Option<Rc<RefCell<TreeNode>>>,
    ) -> impl Iterator<Item = impl Iterator<Item = i32>> {
        let mut q = match root {
            Some(root) => vec![root],
            None => vec![],
        };

        iter::from_fn(move || {
            if q.is_empty() {
                return None;
            }

            let mut new_q = Vec::with_capacity(q.len() * 2);
            let mut ret = Vec::with_capacity(q.len());

            for x in q.drain(..) {
                let x = x.borrow();
                ret.push(x.val);
                if let Some(left) = x.left.as_ref().cloned() {
                    new_q.push(left);
                }
                if let Some(right) = x.right.as_ref().cloned() {
                    new_q.push(right);
                }
            }
            q = new_q;

            Some(ret.into_iter())
        })
    }

    pub fn is_even_odd_tree(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        for (i, mut lvl) in Self::level_iter(root).enumerate() {
            let Some(mut prev) = lvl.next() else {
                continue;
            };
            if i % 2 == 0 {
                if prev % 2 != 1 {
                    return false;
                }

                for curr in lvl {
                    if curr <= prev || curr % 2 != 1 {
                        return false;
                    }
                    prev = curr;
                }
            } else {
                if prev % 2 != 0 {
                    return false;
                }

                for curr in lvl {
                    if curr >= prev || curr % 2 != 0 {
                        return false;
                    }
                    prev = curr;
                }
            }
        }

        true
    }
}

fn main() {}
