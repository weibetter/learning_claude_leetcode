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
 -106 <= nums1[i], nums2[i] <= 10^6

My Plan:
  Combine the two arrays nums1 and nums2
  Get the length of the array
  Sort the array
  if length is odd then walk from left to right using for loop to half way to get median
  if length is even then take the two middle indices, length / 2 - 1 and length / 2 (0-based), and average those two values as f64
  return the median
*/

pub struct Solution;

impl Solution {
    pub fn find_median_sorted_arrays(nums1: Vec<i32>, nums2: Vec<i32>) -> f64 {
        // Why: nums1 is moved into merged, so it can grow to hold every value from both arrays
        let mut merged = nums1;
        // Why: extend appends all of nums2, so the median is taken over the combined values
        merged.extend(nums2);
        // Why: the median is a position in sorted order, so the values must be sorted first
        merged.sort();
        // Why: the length decides whether the median is one value or the average of two
        let length = merged.len();
        if length % 2 == 1 {
            // Why: an odd count has one middle value, at index length / 2 (0-based)
            merged[length / 2] as f64
        } else {
            // Why: an even count has two middle values, at length / 2 - 1 and length / 2
            // Why: as f64 before adding and dividing, so the average keeps its fractional part
            (merged[length / 2 - 1] as f64 + merged[length / 2] as f64) / 2.0
        }
    }
}

fn main(){

}
