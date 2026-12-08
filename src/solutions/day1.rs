use crate::parser::parse_file_from_day;
use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashMap};

struct IdCount {
    id: usize,
    count: usize,
}

impl IdCount {
    fn new(id: usize, count: usize) -> Self {
        IdCount { id, count }
    }
}

impl Eq for IdCount {}

impl PartialEq<Self> for IdCount {
    fn eq(&self, other: &Self) -> bool {
        self.count.eq(&other.count)
    }
}

impl PartialOrd<Self> for IdCount {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.count.partial_cmp(&other.count)
    }
}

impl Ord for IdCount {
    fn cmp(&self, other: &Self) -> Ordering {
        self.count.cmp(&other.count)
    }
}

pub(crate) fn solution1(is_test: bool) -> usize {
    // Three most common ids from the list of inputs, multiplied together
    let input = parse_file_from_day(1, is_test);

    let mut counts = HashMap::new();
    for line in input {
        let val = line.parse::<usize>().unwrap();
        *counts.entry(val).or_insert(0) += 1;
    }

    let mut heap = BinaryHeap::new();
    counts.iter().for_each(|(k, v)| {
        heap.push(IdCount::new(*k, *v));
    });

    match (heap.pop(), heap.pop(), heap.pop()) {
        (Some(x), Some(y), Some(z)) => x.id * y.id * z.id,
        _ => panic!("Expected at least 3 unique ids in the heap but found less. Oopsie."),
    }
}

pub(crate) fn solution2(is_test: bool) -> usize {
    // Three least common ids from the list of inputs, multiplied together
    let input = parse_file_from_day(1, is_test);

    let mut counts = HashMap::new();
    for line in input {
        let val = line.parse::<usize>().unwrap();
        *counts.entry(val).or_insert(0) += 1;
    }

    // Only diff, min heap
    let mut heap = BinaryHeap::new();
    counts.iter().for_each(|(k, v)| {
        heap.push(Reverse(IdCount::new(*k, *v)));
    });

    match (heap.pop(), heap.pop(), heap.pop()) {
        (Some(Reverse(x)), Some(Reverse(y)), Some(Reverse(z))) => x.id * y.id * z.id,
        _ => panic!("Expected at least 3 unique ids in the heap but found less. Oopsie."),
    }
}
