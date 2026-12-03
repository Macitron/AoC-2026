use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let infile = BufReader::new(File::open("input/02").unwrap());
    let steps: Vec<char> = infile.lines().next().unwrap().unwrap().chars().collect();

    let p1_answer = part1(&steps);
    println!("Part 1: {p1_answer}");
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
    let mut dist_traveled = 0;
    let mut rainbow_pos = 0;

    for &c in steps {
        let rainbow_color = RAINBOW[rainbow_pos];
        let distance = pos_of(c) - pos_of(rainbow_color);
        let normalized_dist = if distance == 0 { 6 } else { distance.rem_euclid(6) as usize };

        dist_traveled += normalized_dist;
        rainbow_pos = (rainbow_pos + normalized_dist) % 6;
    }

    dist_traveled
}
