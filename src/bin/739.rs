struct Solution;

impl Solution {
    pub fn daily_temperatures(ts: Vec<i32>) -> Vec<i32> {
        let n = ts.len();
        let mut stk = vec![];
        let mut ans = vec![0; n];

        for (i, t) in ts.iter().enumerate() {
            while let Some(j) = stk.pop() {
                if ts[j] >= *t {
                    stk.push(j);
                    break;
                }
                ans[j] = (i - j) as i32;
            }
            stk.push(i);
        }

        ans
    }
}

fn main() {
    let testcases = [(
        vec![73, 74, 75, 71, 69, 72, 76, 73],
        vec![1, 1, 4, 2, 1, 1, 0, 0],
    )];

    for (input, expected) in testcases {
        // println!("{input:?}");
        let output = Solution::daily_temperatures(input);
        assert_eq!(expected, output);
    }
}
