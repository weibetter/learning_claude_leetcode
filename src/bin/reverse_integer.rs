/*
Given a signed 32-bit integer x, return x with its digits reversed. If reversing x causes the value to go outside the signed 32-bit integer range [-231, 231 - 1], then return 0.

Assume the environment does not allow you to store 64-bit integers (signed or unsigned).

Example 1:
Input: x = 123
Output: 321

Example 2:
Input: x = -123
Output: -321

Example 3:
Input: x = 120
Output: 21
 

Constraints:
  -2^31 <= x <= 2^31 - 1

Easy to remember:
  An i32 holds whole numbers from about -2 billion to about +2 billion.
  Exact range: -2^31 to 2^31 - 1
    = -2,147,483,648 to 2,147,483,647
  Memory hook: 2^31 = 2,147,483,648 ("2 billion, 147 million")
  Results outside this range overflow, so the problem says return 0.

My Plan:
  Turn the integer to a string and store it as a vector
  If the first char is - then print and drop, read the vector in reverse as new starting char
  if char is 0 and no non-zero digit has been printed yet, do not print it (leading zero), repeat for rest of chars.

Where My Plan fell short:
  Overflow: return 0 if the reversed value leaves the i32 range; the plan never mentions it
  Skipping every 0 is wrong (1020 would become 21); only leading zeros are dropped
  No 64-bit integers allowed: overflow must be detected within i32, not by relying on the parser
  LeetCode flagged the parser approach for implicitly using wider integers; checked i32 ops fix that
  "print" should be "return", since the function returns the value
  The constraint is on x, but the reversed value can exceed the same range

Claude Plan:
  Take the last digit of x with % 10 and remove it with / 10, repeat until x is 0
  % keeps the sign of x, so negative inputs produce negative digits with no special case
  Add each digit to the reversed number: reversed * 10 + digit
  Use checked_mul and checked_add so an overflow returns 0 instead of wrapping
  Leading zeros drop out on their own, since 0 * 10 + 0 stays 0
*/

pub struct Solution;

impl Solution {
    pub fn reverse(x: i32) -> i32 {
        let mut n = x;
        let mut reversed: i32 = 0;
        while n != 0 {
            // % keeps the sign of n, so negative inputs give negative digits
            let digit = n % 10;
            n /= 10;
            // checked ops return None when the result leaves i32's range, with no wider type
            match reversed.checked_mul(10).and_then(|r| r.checked_add(digit)) {
                Some(next) => reversed = next,
                None => return 0,
            }
        }
        reversed
    }
}

fn main() {
    println!("{}", Solution::reverse(123));
    println!("{}", Solution::reverse(-123));
    println!("{}", Solution::reverse(120));
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn reverses_examples() {
        assert_eq!(Solution::reverse(123), 321);
        assert_eq!(Solution::reverse(-123), -321);
        assert_eq!(Solution::reverse(120), 21);
    }

    #[test]
    fn drops_only_leading_zeros() {
        assert_eq!(Solution::reverse(1020), 201);
        assert_eq!(Solution::reverse(0), 0);
    }

    #[test]
    fn returns_zero_on_overflow() {
        assert_eq!(Solution::reverse(1534236469), 0);
        assert_eq!(Solution::reverse(2147483647), 0);
        assert_eq!(Solution::reverse(-2147483648), 0);
        assert_eq!(Solution::reverse(-2147483641), -1463847412);
    }
}