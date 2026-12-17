/*
PLAN: longest substring without repeated characters, in one pass.

Goal
  Find the longest run of consecutive bytes where no byte appears twice.

Idea
  Keep a window [left..=right] that is always free of repeats.
  Move right forward one byte at a time, and only move left when a repeat forces it.

Steps
  1. Walk right from index 0 to the end of the string, once.
  2. For each byte, look up where it last appeared (last_seen table, 256 slots).
  3. If that last spot is inside the window (at or after left), move left just past it.
     Otherwise the window is still clean, so left stays put.
  4. Store right + 1 as this byte's new last position (+1 so 0 means "never seen").
  5. The window length is right + 1 - left. Keep the largest one seen (best).

Why it is faster
  - Each byte is visited once and left never moves back: O(n) time.
  - A direct array lookup replaces hashing, and no Vec<char> copy is made.

Invariant
  Every byte inside left..=right is distinct, so the window is always a valid answer.

Limit
  Works on bytes, so it is only correct for ASCII input (the problem guarantees this).

Trace "abba"
  a: window 0..=0, best 1
  b: window 0..=1, best 2
  b: repeat at index 1 is inside the window, so left jumps to 2; window 2..=2
  a: its last spot (0) is before left, so the window stays 2..=3, best stays 2
  Answer: 2
*/

pub struct Solution;

impl Solution {
    pub fn length_of_longest_substring(s: String) -> i32 {
        // Why: one slot per possible byte value, so any byte indexes safely without a panic
        // Why: 0 means "never seen", so each slot stores index + 1
        let mut last_seen = [0usize; 256];
        // Why: left is the tail of the window and only ever moves forward
        let mut left = 0;
        // Why: best only grows, so the longest run found so far is never lost
        let mut best = 0;

        // Why: enumerate gives the index for the window and the byte for the lookup in one pass
        for (right, &byte) in s.as_bytes().iter().enumerate() {
            let prev = last_seen[byte as usize];
            // Why: a previous occurrence only matters if it is still inside the window
            // How: if it is, jump left just past it in one step instead of shrinking one char at a time
            if prev > left {
                left = prev;
            }
            // Why: record this position for the next time this byte appears
            last_seen[byte as usize] = right + 1;
            // Why: the window is left..=right, so its size is right + 1 - left
            best = best.max(right + 1 - left);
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
