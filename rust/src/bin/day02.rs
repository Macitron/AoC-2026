use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let infile = BufReader::new(File::open("input/02").unwrap());
    let steps: Vec<char> = infile.lines().next().unwrap().unwrap().chars().collect();

    let p1_answer = part1(&steps);
    println!("Part 1: {p1_answer}");

    let p2_answer = part2(&steps);
    println!("Part 2: {p2_answer}");
}

const RAINBOW: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn pos_of(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!("what have you done"),
    }
}

fn part1(steps: &[char]) -> usize {
    steps
        .iter()
        .map(|&c| pos_of(c))
        .fold((0, 0), |(dist_traveled, rainbow_pos), c_pos| {
            let distance = c_pos - pos_of(RAINBOW[rainbow_pos]);
            let normalized_dist = if distance == 0 {
                6
            } else {
                distance.rem_euclid(6) as usize
            };

            (
                dist_traveled + normalized_dist,
                (rainbow_pos + normalized_dist) % 6,
            )
        })
        .0
}

fn part2(steps: &[char]) -> usize {
    let color_counts = steps.iter().fold(HashMap::new(), |mut counts, &c| {
        *counts.entry(c).or_insert(0usize) += 1;
        counts
    });

    [0usize, 5, 4, 3, 2, 1]
        .iter()
        .filter(|&idx| color_counts.contains_key(&RAINBOW[*idx]))
        .fold((0, 'x'), |(total_dist, last_color), &idx| {
            let cur_color = RAINBOW[idx];
            (
                total_dist
                    + if last_color == 'x' {
                        6
                    } else {
                        (pos_of(cur_color) - pos_of(last_color)).rem_euclid(6) as usize
                    }
                    + (*color_counts.get(&cur_color).unwrap() - 1) * 6,
                cur_color,
            )
        })
        .0
}
