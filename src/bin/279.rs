struct Solution;

impl Solution {
    pub const fn num_squares(n: i32) -> i32 {
        const MAX_ARR_SIZE: i32 = 10000 + 1;
        let mut dp = [i32::MAX - 0xabc; MAX_ARR_SIZE as usize];
        dp[0] = 0;

        let mut s = 1;
        loop {
            let sqr = s * s;
            if sqr > n {
                break;
            }

            let mut i = sqr;
            loop {
                let d = dp[i as usize - sqr as usize] + 1;
                if d < dp[i as usize] {
                    dp[i as usize] = d;
                }

                i += 1;
                if i > n {
                    break;
                }
            }

            s += 1;
        }

        dp[n as usize]
    }
}

fn main() {
    let testcases = [(12, 3), (13, 2), (7168, 4)];
    for (input, ans) in testcases {
        let output = Solution::num_squares(input);
        assert_eq!(ans, output);
    }
}
