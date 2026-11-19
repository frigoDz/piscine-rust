pub fn diagonals(player: char, table: [[char; 3]; 3]) -> bool {
    (table[0][0] == player && table[1][1] == player && table[2][2] == player)
        || (table[0][2] == player && table[1][1] == player && table[2][0] == player)
}

pub fn horizontal(player: char, table: [[char; 3]; 3]) -> bool {
    table.iter().any(|row| row.iter().all(|&c| c == player))
}

pub fn vertical(player: char, table: [[char; 3]; 3]) -> bool {
    (0..3).any(|col| (0..3).all(|row| table[row][col] == player))
}

pub fn tic_tac_toe(table: [[char; 3]; 3]) -> String {
    for p in ['O', 'X'] {
        if diagonals(p, table) || horizontal(p, table) || vertical(p, table) {
            return format!("player {} won", p);
        }
    }
    "tie".to_string()
}
