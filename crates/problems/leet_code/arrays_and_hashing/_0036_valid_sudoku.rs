use std::collections::HashSet;

struct Solution;

// problem: https://leetcode.com/problems/valid-sudoku/
impl Solution {
    pub fn is_valid_sudoku(board: Vec<Vec<char>>) -> bool {
        let mut rows: Vec<HashSet<char>> = vec![HashSet::new(); 9];
        let mut cols: Vec<HashSet<char>> = vec![HashSet::new(); 9];
        let mut squares: Vec<HashSet<char>> = vec![HashSet::new(); 9];

        for row in 0..9 {
            for col in 0..9 {
                if board[row][col] == '.' {
                    continue;
                }

                let char = board[row][col];

                let square_i = (row / 3) * 3 + (col / 3);

                if !rows[row].insert(char)
                    || !cols[col].insert(char)
                    || !squares[square_i].insert(char)
                {
                    return false;
                }
            }
        }

        true
    }
}

fn main() {
    assert_eq!(
        Solution::is_valid_sudoku(
            [
                ["5", "3", ".", ".", "7", ".", ".", ".", "."],
                ["6", ".", ".", "1", "9", "5", ".", ".", "."],
                [".", "9", "8", ".", ".", ".", ".", "6", "."],
                ["8", ".", ".", ".", "6", ".", ".", ".", "3"],
                ["4", ".", ".", "8", ".", "3", ".", ".", "1"],
                ["7", ".", ".", ".", "2", ".", ".", ".", "6"],
                [".", "6", ".", ".", ".", ".", "2", "8", "."],
                [".", ".", ".", "4", "1", "9", ".", ".", "5"],
                [".", ".", ".", ".", "8", ".", ".", "7", "9"]
            ]
            .into_iter()
            .map(|row| row.into_iter().map(|s| s.chars().next().unwrap()).collect())
            .collect()
        ),
        true
    );

    assert_eq!(
        Solution::is_valid_sudoku(
            [
                ["8", "3", ".", ".", "7", ".", ".", ".", "."],
                ["6", ".", ".", "1", "9", "5", ".", ".", "."],
                [".", "9", "8", ".", ".", ".", ".", "6", "."],
                ["8", ".", ".", ".", "6", ".", ".", ".", "3"],
                ["4", ".", ".", "8", ".", "3", ".", ".", "1"],
                ["7", ".", ".", ".", "2", ".", ".", ".", "6"],
                [".", "6", ".", ".", ".", ".", "2", "8", "."],
                [".", ".", ".", "4", "1", "9", ".", ".", "5"],
                [".", ".", ".", ".", "8", ".", ".", "7", "9"]
            ]
            .into_iter()
            .map(|row| row.into_iter().map(|s| s.chars().next().unwrap()).collect())
            .collect()
        ),
        false
    );
}
