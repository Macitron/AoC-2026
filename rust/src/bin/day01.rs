#![feature(binary_heap_into_iter_sorted)]

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let infile = BufReader::new(File::open("../input/01").unwrap());
    let ids = infile
        .lines()
        .map(|res| res.unwrap())
        .map(|line| line.parse::<u32>().unwrap())
        .collect::<Vec<u32>>();

    let p1_answer = solve(&ids, false);
    println!("Part 1: {}", p1_answer);

    let p2_answer = solve(&ids, true);
    println!("Part 2: {}", p2_answer);
}

struct IdCount {
    id: u32,
    count: u32,
    reverse: bool,
}

impl Eq for IdCount {}

impl PartialEq<Self> for IdCount {
    fn eq(&self, other: &Self) -> bool {
        self.count == other.count
    }
}

impl PartialOrd<Self> for IdCount {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if self.reverse {
            other.count.partial_cmp(&self.count)
        } else {
            self.count.partial_cmp(&other.count)
        }
    }
}

impl Ord for IdCount {
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp(other).unwrap()
    }
}

fn solve(ids: &[u32], reverse: bool) -> u32 {
    ids.iter()
        .fold(HashMap::new(), |mut map, id| {
            *map.entry(*id).or_insert(0u32) += 1u32;
            map
        })
        .iter()
        .fold(BinaryHeap::new(), |mut heap, (id, count)| {
            heap.push(IdCount {
                id: *id,
                count: *count,
                reverse,
            });
            heap
        })
        .into_iter_sorted()
        .take(3)
        .fold(1, |a, b| a * b.id)
}
