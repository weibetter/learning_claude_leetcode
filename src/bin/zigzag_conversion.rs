/*
The string "PAYPALISHIRING" is written in a zigzag pattern on a given number of rows like this: (you may want to display this pattern in a fixed font for better legibility)

P   A   H   N
A P L S I I G
Y   I   R
And then read line by line: "PAHNAPLSIIGYIR"

Write the code that will take a string and make this conversion given a number of rows:

string convert(string s, int numRows);
 

Example 1:

Input: s = "PAYPALISHIRING", numRows = 3
Output: "PAHNAPLSIIGYIR"
Example 2:

Input: s = "PAYPALISHIRING", numRows = 4
Output: "PINALSIGYAHRPI"
Explanation:
P     I    N
A   L S  I G
Y A   H R
P     I
Example 3:

Input: s = "A", numRows = 1
Output: "A"
 
Constraints:
  1 <= s.length <= 1000
  s consists of English letters (lower-case and upper-case), ',' and '.'.
  1 <= numRows <= 1000

*/

pub struct Solution;

impl Solution {
    pub fn convert(s: String, num_rows: i32) -> String {
        if num_rows <= 1 {
            return s;
        }

        let chars: Vec<char> = s.chars().collect();
        let rows = num_rows as usize;

        if rows >= chars.len() {
            return s;
        }

        // Double vector to represent the grid, initialized with None values
        let mut grid = vec![vec![None; chars.len()]; rows];
        let (mut row, mut col) = (0, 0);
        let mut going_down = true;

        // PAYPALISHIRING
        // rowNum is 3
        for ch in chars {
            // Grid representation:
            // P   A   H   N
            // A P L S I I G
            // Y   I   R
            grid[row][col] = Some(ch);

            if going_down {
                // If we are at the last row, we need to change direction
                if row == rows - 1 {
                    going_down = false;
                    row -= 1;
                    col += 1;
                } else {
                    row += 1;
                }
            } else if row == 0 {
                going_down = true;
                row += 1;
            } else {
                // Two steps: move up one row and right one column
                row -= 1;
                col += 1;
            }
        }

        let mut result = String::new();
        for grid_row in grid {
            for ch in grid_row.into_iter().flatten() {
                result.push(ch);
            }
        }

        result
    }
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn converts_three_rows() {
        assert_eq!(
            Solution::convert("PAYPALISHIRING".to_string(), 3),
            "PAHNAPLSIIGYIR"
        );
    }

    #[test]
    fn converts_four_rows() {
        assert_eq!(
            Solution::convert("PAYPALISHIRING".to_string(), 4),
            "PINALSIGYAHRPI"
        );
    }

    #[test]
    fn handles_one_row_and_more_rows_than_characters() {
        assert_eq!(Solution::convert("A".to_string(), 1), "A");
        assert_eq!(Solution::convert("AB".to_string(), 3), "AB");
    }
}