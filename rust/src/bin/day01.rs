use std::cmp::{Ordering, Reverse};
use std::collections::hash_map::Entry;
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

    let p1_answer = part1(&ids);
    println!("Part 1: {}", p1_answer);

    let p2_answer = part2(&ids);
    println!("Part 2: {}", p2_answer);
}

struct IdCount((u32, u32));

impl IdCount {
    fn id(&self) -> u32 {
        self.0.0
    }

    fn count(&self) -> u32 {
        self.0.1
    }
}

impl Eq for IdCount {}

impl PartialEq<Self> for IdCount {
    fn eq(&self, other: &Self) -> bool {
        self.count() == other.count()
    }
}

impl PartialOrd<Self> for IdCount {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.count().partial_cmp(&other.count())
    }
}

impl Ord for IdCount {
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp(other).unwrap()
    }
}

fn part1(ids: &[u32]) -> u32 {
    ids.iter()
        .fold(HashMap::new(), |mut map, id| {
            *map.entry(*id).or_insert(0u32) += 1u32;
            map
        })
        .iter()
        .fold(BinaryHeap::new(), |mut heap, (id, count)| {
            heap.push(IdCount((*id, *count)));
            heap
        })
        .iter()
        // it might not be obvious why this works: `.take()` doesn't continuously call `pop()`,
        // but rather iterates over the underlying vector store, which isn't what we want in the
        // general sense. BUT, this problem only needs the top 3 elements in the heap, which will
        // be in the order that we need in the underlying vector. QED
        .take(3)
        .fold(1, |a, b| a * b.id())
}

fn part2(ids: &[u32]) -> u32 {
    // literally the EXACT same thing as part 1 but the binaryheap fold wraps IdCount in a Reverse
    ids.iter()
        .fold(HashMap::new(), |mut map, id| {
            *map.entry(*id).or_insert(0u32) += 1u32;
            map
        })
        .iter()
        .fold(BinaryHeap::new(), |mut heap, (id, count)| {
            heap.push(Reverse(IdCount((*id, *count))));
            heap
        })
        .iter()
        .take(3)
        .fold(1, |a, b| a * b.0.id())
}
