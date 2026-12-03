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
    // sketch of the proof:
    // - consume all the Rs, as that will start with displacement by 6 and keep adding 6s
    // - then consume all the Vs, as that will displace by 5 once and then keep adding 6s
    // - then consume all the Bs, as that will displace by 5 once and then keep adding 6s
    // - keep going backwards for GYO
    // - if any color is missing then calculate the distance from the last existing color
    // - show this maximizes the distance traveled

    let color_counts = steps.iter().fold(HashMap::new(), |mut counts, &c| {
        *counts.entry(c).or_insert(0usize) += 1;
        counts
    });
    eprintln!("color counts = {color_counts:#?}");

    let mut total_dist = 0;
    let mut last_color = 'x'; // bogus initial value
    for &idx in [0usize, 5, 4, 3, 2, 1]
        .iter()
        .filter(|&idx| color_counts.contains_key(&RAINBOW[*idx]))
    {
        let cur_color = RAINBOW[idx];
        let color_count = *color_counts.get(&cur_color).unwrap();
        let init_displacement = if last_color == 'x' {
            6usize
        } else {
            (pos_of(cur_color) - pos_of(last_color)).rem_euclid(6) as usize
        };
        total_dist += init_displacement + (color_count - 1) * 6;
        last_color = cur_color;
    }

    total_dist
}
