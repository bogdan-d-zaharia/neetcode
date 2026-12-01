pub struct Solution;

impl Solution {
    pub fn rob1(nums: Vec<i32>) -> i32 {
        if nums.len() == 1 {
            return nums[0];
        }

        let mut dp2 = nums[0];
        let mut dp1 = nums[0].max(nums[1]);

        for i in 2..nums.len() {
            let t = nums[i] + dp2;
            dp2 = dp1;
            dp1 = t.max(dp2);
        }

        dp1
    }

    pub fn rob(nums: Vec<i32>) -> i32 {
        if nums.len() == 1 {
            return nums[0];
        }
        
        let a = Self::rob1(nums[..nums.len() - 1].to_vec());
        let b = Self::rob1(nums[1..].to_vec());

        a.max(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_examples() {
        assert_eq!(Solution::rob(vec![1, 1, 3, 3]), 4);
        assert_eq!(Solution::rob(vec![2, 9, 8, 3, 6]), 15);
    }

    #[test]
    fn test_edge_cases() {
        assert_eq!(Solution::rob(vec![1]), 1);
        assert_eq!(Solution::rob(vec![2, 1]), 2);
        assert_eq!(Solution::rob(vec![2, 1, 1, 2]), 3);
        assert_eq!(Solution::rob(vec![2, 1, 1, 3]), 4);
        assert_eq!(Solution::rob(vec![3, 1, 1, 2]), 4);
    }
}