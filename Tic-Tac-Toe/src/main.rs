use std::io::{self, Write};

const PLAYER1: char = 'O';
const PLAYER2: char = 'X';
const BOARD_SIZE: usize = 3;

type BOARD = [[char; BOARD_SIZE]; BOARD_SIZE];

fn main() {
    let mut board: BOARD = [[' '; BOARD_SIZE]; BOARD_SIZE];
    let mut current_player = PLAYER1;

    println!("Welcome to Tic-Tac-Toe!");
    println!("Players will take turns entering row and column numbers (1-{}).", BOARD_SIZE);

    loop {
        print_board(&board);
        println!("Player {}'s turn.", current_player);

        let (row, col) = get_move(&board);
        board[row][col] = current_player;

        if check_win(&board, current_player) {
            print_board(&board);
            println!("Player {} wins!", current_player);
            break;
        }

        if check_draw(&board) {
            print_board(&board);
            println!("It's a draw!");
            break;
        }

        current_player = if current_player == PLAYER1 { PLAYER2 } else { PLAYER1 };
    }
}

fn print_board(board: &BOARD) {
    println!("\n  1   2   3 ");
    for (r, row) in board.iter().enumerate() {
        print!("{} ", r + 1);
        for (c, &cell) in row.iter().enumerate() {
            print!(" {} ", cell);
            if c < BOARD_SIZE - 1 {
                print!("|");
            }
        }
        println!();
        if r < BOARD_SIZE - 1 {
            println!("  ---+---+---");
        }
    }
    println!();
}

fn get_move(board: &BOARD) -> (usize, usize) {
    loop {
        print!("Enter row and column (e.g. '1 2' or '1,2'): ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            println!("Failed to read input. Try again.");
            continue;
        }

        let coords: Vec<usize> = input
            .replace(',', " ")
            .split_whitespace()
            .filter_map(|s| s.parse::<usize>().ok())
            .collect();

        if coords.len() != 2 {
            println!("Please enter exactly two numbers separated by space or comma.");
            continue;
        }

        let (r, c) = (coords[0], coords[1]);

        if r < 1 || r > BOARD_SIZE || c < 1 || c > BOARD_SIZE {
            println!("Row and column must be between 1 and {}!", BOARD_SIZE);
            continue;
        }

        let row = r - 1;
        let col = c - 1;

        if board[row][col] != ' ' {
            println!("Cell ({}, {}) is already occupied!", r, c);
            continue;
        }

        return (row, col);
    }
}

fn check_win(board: &BOARD, player: char) -> bool {
    // Check rows & columns
    for i in 0..BOARD_SIZE {
        if (0..BOARD_SIZE).all(|j| board[i][j] == player) {
            return true;
        }
        if (0..BOARD_SIZE).all(|j| board[j][i] == player) {
            return true;
        }
    }

    // Check main diagonal
    if (0..BOARD_SIZE).all(|i| board[i][i] == player) {
        return true;
    }

    // Check anti-diagonal
    if (0..BOARD_SIZE).all(|i| board[i][BOARD_SIZE - 1 - i] == player) {
        return true;
    }

    false
}

fn check_draw(board: &BOARD) -> bool {
    board.iter().all(|row| row.iter().all(|&cell| cell != ' '))
}

