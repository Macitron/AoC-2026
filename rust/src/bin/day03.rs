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

    let p2_answer = part2(&tree_grid);
    println!("Part 2: {p2_answer}");
}

fn part1(tree_grid: &[Vec<char>]) -> u32 {
    let mut square_count = 0;

    for (top_idx, top_row) in tree_grid.iter().enumerate().take(tree_grid.len() - 1) {
        'left_col: for (left_idx, &left_char) in top_row.iter().enumerate().take(top_row.len() - 1)
        {
            if left_char != '#' {
                continue;
            }

            // look for another # in the same row
            for (right_idx, &right_char) in top_row[left_idx + 1..].iter().enumerate() {
                let right_idx = (left_idx + 1) + right_idx;
                let s = right_idx - left_idx;
                // if the side length of the square is greater than the number of rows left, start
                // looking for a new top left
                if s > (tree_grid.len() - 1) - top_idx {
                    continue 'left_col;
                }
                if right_char != '#' {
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

fn part2(tree_grid: &[Vec<char>]) -> u32 {
    let mut square_count = 0;

    // "one/two/three/four" = starting point/rotated once/rotated twice/rotated thrice
    for (first_row_idx, first_row) in tree_grid.iter().enumerate().take(tree_grid.len() - 1) {
        for (first_col_idx, &first_char) in first_row.iter().enumerate().take(first_row.len() - 1) {
            if first_char != '#' {
                continue;
            }

            // look for trees in the spaces:
            // a) strictly to the right
            // b) on the same row or below
            // e.g.
            //   ....
            //   .#XX
            //   ..XX
            //   ..XX
            'second_row: for (second_row_idx, second_row) in
                tree_grid[first_row_idx..].iter().enumerate()
            {
                let second_row_idx = first_row_idx + second_row_idx;
                for (second_col_idx, &second_char) in
                    second_row[first_col_idx + 1..].iter().enumerate()
                {
                    let second_col_idx = (first_col_idx + 1) + second_col_idx;
                    if second_char != '#' {
                        continue;
                    }

                    // we have an offset! now check for the other two in rotated positions
                    let (right_offset, down_offset) = (
                        second_col_idx - first_col_idx,
                        second_row_idx - first_row_idx,
                    );

                    // total vertical offset: one rotation to the second puts us down by
                    // down_offset, and another rotation to the third puts us down by right_offset.
                    //   = down_offset + right_offset.
                    // total horizontal offset:
                    //   1->2 = +right_offset, 2->3 = -down_offset, 3->4 = -right_offset
                    //   = -down_offset
                    if first_row_idx + (down_offset + right_offset) >= tree_grid.len() {
                        // going farther right won't make it fit, so look for a new row
                        continue 'second_row;
                    }
                    // first_col_idx - down_offset < 0
                    // first_col_idx < down_offset (i just don't wanna deal with usize and i32 bs)
                    if first_col_idx < down_offset {
                        // going farther down won't make it fit, so abandon the second altogether
                        break 'second_row;
                    }

                    // now we can check to our heart's content :)
                    // third row: second row + right_offset
                    // third col: second col - down_offset
                    // fourth row: third row - down_offset
                    // fourth col: third col - right_offset
                    let (third_row_idx, third_col_idx) =
                        (second_row_idx + right_offset, second_col_idx - down_offset);
                    let (fourth_row_idx, fourth_col_idx) =
                        (third_row_idx - down_offset, third_col_idx - right_offset);
                    if tree_grid[third_row_idx][third_col_idx] == '#'
                        && tree_grid[fourth_row_idx][fourth_col_idx] == '#'
                    {
                        square_count += 1;
                    }
                }
            }
        }
    }

    square_count
}
