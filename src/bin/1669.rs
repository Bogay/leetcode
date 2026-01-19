// Definition for singly-linked list.
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}

struct Solution;

impl Solution {
    pub fn merge_in_between(
        list1: Option<Box<ListNode>>,
        a: i32,
        b: i32,
        list2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let (list1, list3) = Self::split_at(list1, a as usize);
        let (_, list3) = Self::split_at(list3, (b - a) as usize);

        let list1 = Self::append(list1, list2);
        Self::append(list1, list3)
    }

    fn split_at(
        mut list: Option<Box<ListNode>>,
        n: usize,
    ) -> (Option<Box<ListNode>>, Option<Box<ListNode>>) {
        let mut node = &mut list;
        for _ in 0..n - 1 {
            match node {
                x @ Some(_) => {
                    node = &mut x.as_mut().unwrap().next;
                }
                None => {
                    return (list, None);
                }
            }
        }

        let h = node.as_deref_mut().unwrap().next.take();
        (list, h)
    }

    fn last_mut(list: &mut Option<Box<ListNode>>) -> &mut Option<Box<ListNode>> {
        let mut node = list;

        loop {
            match node {
                x @ Some(_) => {
                    if x.as_ref().unwrap().next.is_none() {
                        return x;
                    }
                    node = &mut x.as_mut().unwrap().next;
                }
                other @ _ => {
                    return other;
                }
            }
        }
    }

    fn append(list1: Option<Box<ListNode>>, list2: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        match (list1, list2) {
            (Some(list1), Some(list2)) => {
                let mut list1 = Some(list1);
                let tail = Self::last_mut(&mut list1);
                assert!(tail.is_some());
                tail.as_mut().unwrap().next = Some(list2);

                list1
            }
            (Some(l), None) | (None, Some(l)) => Some(l),
            (None, None) => None,
        }
    }
}

fn main() {}
