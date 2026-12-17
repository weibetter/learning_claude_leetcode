/*
Given two sorted arrays nums1 and nums2 of size m and n respectively, return the median of the two sorted arrays.

The overall run time complexity should be O(log (m+n)).

Example 1:

Input: nums1 = [1,3], nums2 = [2]
Output: 2.00000
Explanation: merged array = [1,2,3] and median is 2.
Example 2:

Input: nums1 = [1,2], nums2 = [3,4]
Output: 2.50000
Explanation: merged array = [1,2,3,4] and median is (2 + 3) / 2 = 2.5.

Constraints:
 nums1.length == m
 nums2.length == n
 0 <= m <= 1000
 0 <= n <= 1000
 1 <= m + n <= 2000
 -10^6 <= nums1[i], nums2[i] <= 10^6

My Plan:
  Binary search how many elements to take from the shorter array into the left half.
  The left half holds half = (m + n + 1) / 2 elements, so the longer array contributes half - i.
  Every element in the left half must be <= every element in the right half.
  Compare the values on each side of the split:
    short_left, short_right from the shorter array
    long_left, long_right from the longer array
  If short_left <= long_right and long_left <= short_right, the split is valid:
    odd total: median = max(short_left, long_left)
    even total: median = (max(short_left, long_left) + min(short_right, long_right)) / 2
  If short_left > long_right, take fewer from the shorter array.
  Otherwise, take more from the shorter array.
  A missing neighbor (before the start or past the end) uses i32::MIN or i32::MAX.
  Cost: O(log(min(m, n))), which is within O(log(m+n)).
*/

pub struct Solution;

impl Solution {
    pub fn find_median_sorted_arrays(nums1: Vec<i32>, nums2: Vec<i32>) -> f64 {
        // Why: searching the shorter array keeps the cost at O(log(min(m, n)))
        let (short, long) = if nums1.len() <= nums2.len() {
            (nums1.as_slice(), nums2.as_slice())
        } else {
            (nums2.as_slice(), nums1.as_slice())
        };
        // Why: slices view the existing values, so nothing is copied
        let m = short.len();
        let n = long.len();
        let total = m + n;
        // Why: the left half takes the extra element when the total is odd
        let half = (total + 1) / 2;
        // Why: i is how many elements come from short, so it can be anywhere from 0 to m
        let mut lo = 0;
        let mut hi = m;

        loop {
            // Why: testing the midpoint of the remaining range halves the search each time
            let i = (lo + hi) / 2;
            // Why: the rest of the left half must come from long, so j follows from i
            // Why: m <= n and half >= m, so half - i never underflows
            let j = half - i;

            // Why: i32::MIN as a missing left neighbor never wins the max
            let short_left = if i == 0 { i32::MIN } else { short[i - 1] };
            // Why: i32::MAX as a missing right neighbor never wins the min
            let short_right = if i == m { i32::MAX } else { short[i] };
            let long_left = if j == 0 { i32::MIN } else { long[j - 1] };
            let long_right = if j == n { i32::MAX } else { long[j] };

            if short_left <= long_right && long_left <= short_right {
                // Why: every left-half value is <= every right-half value, so the largest left value is a middle value
                let left_max = short_left.max(long_left);
                if total % 2 == 1 {
                    // Why: an odd total has one median, the largest value on the left
                    return left_max as f64;
                }
                // Why: an even total averages the largest left value with the smallest right value
                let right_min = short_right.min(long_right);
                // Why: as f64 before adding and dividing keeps the fractional part
                return (left_max as f64 + right_min as f64) / 2.0;
            } else if short_left > long_right {
                // Why: short gave too many values to the left half, so i moves left
                // Why: short_left > long_right means i > 0, so i - 1 cannot underflow
                hi = i - 1;
            } else {
                // Why: long_left > short_right, so short gave too few values to the left half and i moves right
                lo = i + 1;
            }
        }
    }
}

fn main(){

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(Solution::find_median_sorted_arrays(vec![1, 3], vec![2]), 2.0);
        assert_eq!(Solution::find_median_sorted_arrays(vec![1, 2], vec![3, 4]), 2.5);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::find_median_sorted_arrays(vec![], vec![1]), 1.0);
        assert_eq!(Solution::find_median_sorted_arrays(vec![2], vec![]), 2.0);
        assert_eq!(Solution::find_median_sorted_arrays(vec![1, 2, 3], vec![]), 2.0);
        assert_eq!(Solution::find_median_sorted_arrays(vec![4, 5], vec![1, 2, 3]), 3.0);
        assert_eq!(Solution::find_median_sorted_arrays(vec![-5, -1], vec![-3]), -3.0);
    }
}
