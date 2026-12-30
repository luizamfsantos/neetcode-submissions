impl Solution {
    pub fn is_valid_sudoku(board: Vec<Vec<char>>) -> bool {
        let mut rows = [[false; 9]; 9];
        let mut cols = [[false; 9]; 9];
        let mut boxes = [[false; 9]; 9];
        for (r, row) in board.iter().enumerate() {
            for (c, val) in row.iter().enumerate() {
                if let Some(val) = val.to_digit(10) {
                    // we know we're only going to get values up to 9
                    if val > 9 || val < 1 {
                        return false;
                    }
                    let b_id: usize = (r / 3) * 3 + (c / 3);
                    let val = (val - 1) as usize;
                    if rows[r][val] || cols[c][val] || boxes[b_id][val] {
                        return false;
                    }
                    rows[r][val] = true;
                    cols[c][val] = true;
                    boxes[b_id][val] = true;
                }
            }
        }
        true

    }
}
