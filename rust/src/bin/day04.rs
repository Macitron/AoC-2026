use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let infile = BufReader::new(File::open("input/04").unwrap());
    let instructions: Vec<Vec<char>> = infile
        .lines()
        .map(|line| line.unwrap().chars().collect())
        .collect();

    // let test_str = "??b?????";
    // let instructions: Vec<Vec<char>> = test_str
    //     .lines()
    //     .map(|line| line.chars().collect())
    //     .collect();

    let p1_answer = part1(&instructions);
    println!("Part 1: {p1_answer}");

    let p2_barcode = instructions.concat();
    let p2_answer = line_isns(&p2_barcode);
    println!("Part 2: {p2_answer}");
}

fn line_isns(line: &[char]) -> usize {
    'pfx_len: for pfx_len in 1..line.len() {
        let pfx = &line[0..pfx_len];
        for (pfx_idx, &pfx_c) in pfx.iter().enumerate() {
            let mut target_c = if pfx_c == '?' { None } else { Some(pfx_c) };
            let mut bounce = 0;
            while pfx_idx + (bounce * pfx_len) < line.len() {
                let next_idx = pfx_idx + (bounce * pfx_len);
                let next_c = line[next_idx];

                if target_c.is_none() && next_c != '?' {
                    target_c = Some(next_c);
                } else if target_c.is_some() && next_c == '?' {
                    bounce += 1;
                    continue;
                } else if let Some(c) = target_c
                    && next_c != c
                {
                    continue 'pfx_len;
                }

                bounce += 1;
            }
        }
        return pfx_len;
    }

    line.len()
}

fn part1(isns: &[Vec<char>]) -> usize {
    isns.iter().map(|line| line_isns(line)).sum()
}
