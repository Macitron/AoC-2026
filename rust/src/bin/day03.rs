use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let infile = BufReader::new(File::open("input/03").unwrap());
    let tree_grid: Vec<Vec<char>> = infile
        .lines()
        .map(|line| line.unwrap().chars().collect())
        .collect();

    let p1_answer = part1(&tree_grid);
    println!("Part 1: {p1_answer}");
}

fn part1(tree_grid: &[Vec<char>]) -> u32 {
    let mut square_count = 0;

    for (top_idx, top_row) in tree_grid.iter().enumerate().take(tree_grid.len() - 1) {
        'left_col: for (left_idx, &left_col) in top_row.iter().enumerate().take(top_row.len() - 1) {
            if left_col != '#' {
                continue;
            }

            // look for another # in the same row
            for (right_idx, &right_col) in top_row[left_idx + 1..].iter().enumerate() {
                let right_idx = (left_idx + 1) + right_idx;
                let s = right_idx - left_idx;
                // if the side length of the square is greater than the number of rows left, start
                // looking for a new top left
                if s > (tree_grid.len() - 1) - top_idx {
                    continue 'left_col;
                }
                if right_col != '#' {
                    continue;
                }

                let bottom_idx = top_idx + s;
                if tree_grid[bottom_idx][left_idx] == '#' && tree_grid[bottom_idx][right_idx] == '#'
                {
                    square_count += 1;
                }
            }
        }
    }

    square_count
}
