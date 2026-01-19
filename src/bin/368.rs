struct Solution;

impl Solution {
    pub fn largest_divisible_subset(mut nums: Vec<i32>) -> Vec<i32> {
        nums.sort();

        let n = nums.len();
        let mut dp = vec![1; n];
        let mut arg_dp = vec![usize::MAX; n];

        let mut ans = 0;
        let mut arg_ans = 0;
        for (i, x) in nums.iter().enumerate().skip(1) {
            let (prev_d, prev_i) = (0..i)
                .filter(|&j| *x % nums[j] == 0)
                .map(|j| (dp[j], j))
                .max()
                .unwrap_or((0, usize::MAX));
            // eprintln!("{i} {prev_d} {prev_i}");
            dp[i] = prev_d + 1;
            arg_dp[i] = prev_i;
            if dp[i] > ans {
                ans = dp[i];
                arg_ans = i;
            }
        }

        // eprintln!("{dp:?}");
        // eprintln!("{arg_dp:?}");
        // eprintln!("{arg_ans}");
        // eprintln!("{ans}");

        let mut ans_v = vec![];
        ans_v.push(nums[arg_ans]);
        loop {
            arg_ans = arg_dp[arg_ans];
            if arg_ans == usize::MAX {
                break ans_v;
            }
            ans_v.push(nums[arg_ans]);
        }
    }
}

fn main() {
    let testcases = [
        (vec![1, 2, 4, 8], vec![1, 2, 4, 8]),
        (vec![1, 2, 3], vec![1, 2]),
        (vec![3, 17], vec![17]),
    ];
    for (input, mut answer) in testcases {
        let mut output = Solution::largest_divisible_subset(input);
        output.sort();
        answer.sort();
        assert_eq!(answer, output);
    }
}
