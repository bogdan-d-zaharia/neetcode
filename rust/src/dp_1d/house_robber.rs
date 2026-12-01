pub struct Solution;

impl Solution {
    pub fn rob(nums: Vec<i32>) -> i32 {
        if nums.len() == 1 {
            return nums[0];
        }

        // Uses the "vec" macro ("!"), equivalent to
        // let mut v = Vec::new();
        // v.push(nums[0]);
        // v.push(nums[0].max(nums[1]));
        // Currently pushing the incremental result at the end of it.
        // Could have also used 2 variables to optimize for memory.
        let mut dp = vec![nums[0], nums[0].max(nums[1])];

        for i in 2..nums.len() {
            let a = nums[i] + dp[i - 2];
            let b = dp[i - 1];
            dp.push(a.max(b));
        }

        *dp.last().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_examples() {
        assert_eq!(Solution::rob(vec![1, 1, 3, 3]), 4);
        assert_eq!(Solution::rob(vec![2, 9, 8, 3, 6]), 16);
    }

    #[test]
    fn test_edge_cases() {
        assert_eq!(Solution::rob(vec![1]), 1);
        assert_eq!(Solution::rob(vec![2, 1]), 2);
        assert_eq!(Solution::rob(vec![2, 1, 1, 2]), 4);
    }
}