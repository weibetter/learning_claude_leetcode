/*
Given a string s, find the length of the longest substring without duplicate characters.

Example 1:

Input: s = "abcabcbb"
Output: 3
Explanation: The answer is "abc", with the length of 3. Note that "bca" and "cab" are also correct answers.
Example 2:

Input: s = "bbbbb"
Output: 1
Explanation: The answer is "b", with the length of 1.
Example 3:

Input: s = "pwwkew"
Output: 3
Explanation: The answer is "wke", with the length of 3.
Notice that the answer must be a substring, "pwke" is a subsequence and not a substring.
 
Constraints:
  0 <= s.length <= 10^5
  s consists of English letters, digits, symbols and spaces.

My Plan:
  Use the finger to trace each character from beginning to next char then next until duplicate char is found then
  stop. That is my length.
  I recall this can be a moving window and it does not have to start with the first character and repeat enlarging
  the window until end of string. Repeat.
  Then AI corrected me that keep the right edge moving until duplicate char is found. Then move the left edge forward
  to remove that duplicate char. Each move records the length and holds the highest value.

*/

use std::collections::HashSet;

pub struct Solution;

impl Solution {
    pub fn length_of_longest_substring(s: String) -> i32 {
        // Why: s[i] won't compile and byte indexing can split a multi-byte char, so chars() gives safe, numbered characters
        // Why: collecting into a Vec pays one O(n) copy so chars[left] and chars[right] are O(1) lookups
        let chars: Vec<char> = s.chars().collect();
        // Why: contains() and insert() are O(1) on average, and a set can never hold a duplicate, so the window stays unique
        let mut window = HashSet::new();
        // Why: left is the tail of the window; it only moves forward, so no char is ever revisited
        // Why: usize because Rust indexes with usize, and inference makes it usize from chars[left]
        let mut left = 0;
        // Why: best only ever grows, so the longest run found so far is never lost
        // Why: best.max(x) reads as "best becomes the larger of itself and x", with no branch to get wrong
        let mut best = 0;

        // Why: the right edge must visit every index exactly once, in order; 0..len is half-open, so it stops at the last index
        // Why: a for range removes the off-by-one risk of a manual counter, and an empty string gives an empty range
        for right in 0..chars.len() {
            // Why: the number of removals depends on the data, so a while loop is needed, not an if
            // How: keep dropping the oldest char on the left until chars[right] is no longer in the window
            // Why: one drop is not always enough; in "abba", the second b needs both a and b removed
            // Feel: the window tightens like a grip until the clash finally lets go
            while window.contains(&chars[right]) {
                window.remove(&chars[left]);
                left += 1;
            }
            // Why: insert only after clearing the clash, so the set never holds a duplicate
            window.insert(chars[right]);
            // Why: both edges are inclusive, so the length is right - left + 1; the +1 is the classic off-by-one trap
            best = best.max(right - left + 1);
        }

        best as i32
    }
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(Solution::length_of_longest_substring("abcabcbb".to_string()), 3);
        assert_eq!(Solution::length_of_longest_substring("bbbbb".to_string()), 1);
        assert_eq!(Solution::length_of_longest_substring("pwwkew".to_string()), 3);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::length_of_longest_substring("".to_string()), 0);
        assert_eq!(Solution::length_of_longest_substring("a".to_string()), 1);
        assert_eq!(Solution::length_of_longest_substring("abba".to_string()), 2);
        assert_eq!(Solution::length_of_longest_substring("dvdf".to_string()), 3);
    }
}