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

    fn from_slice(vals: &[i32]) -> Option<Self> {
        let nodes = vals.iter().map(|val| Self::new(*val));

        let mut dummy = Box::new(ListNode::new(-1));
        let mut head = Some(&mut dummy);
        for node in nodes {
            head.as_mut().unwrap().next = Some(Box::new(node));
            head = head.unwrap().next.as_mut();
        }

        dummy.next.map(|n| *n)
    }
}

struct Solution;

impl Solution {
    pub fn remove_nth_from_end(head: Option<Box<ListNode>>, mut n: i32) -> Option<Box<ListNode>> {
        Self::_remove_nth_from_end(head, &mut n)
    }

    fn _remove_nth_from_end(head: Option<Box<ListNode>>, n: &mut i32) -> Option<Box<ListNode>> {
        match head {
            None => None,
            Some(mut head) => {
                head.next = Self::_remove_nth_from_end(head.next, n);
                *n -= 1;
                if *n == 0 {
                    return head.next;
                }
                Some(head)
            }
        }
    }
}

fn main() {}
