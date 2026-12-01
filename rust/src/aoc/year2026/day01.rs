use std::collections::HashMap;

pub fn part1(input: &str) -> u32 {
    let counts = input
        .lines()
        .fold(HashMap::<&str, u32>::new(), |mut acc, id| {
            *acc.entry(id).or_default() += 1;
            acc
        });

    let mut entries: Vec<_> = counts.iter().collect();
    entries.sort_unstable_by(|a, b| b.1.cmp(a.1));
    entries
        .iter()
        .take(3)
        .map(|e| e.0.parse::<u32>().unwrap())
        .product()
}

pub fn part2(input: &str) -> u32 {
    let counts = input
        .lines()
        .fold(HashMap::<&str, u32>::new(), |mut acc, id| {
            *acc.entry(id).or_default() += 1;
            acc
        });

    let mut entries: Vec<_> = counts.iter().collect();
    entries.sort_unstable_by_key(|a| a.1);
    entries
        .iter()
        .take(3)
        .map(|e| e.0.parse::<u32>().unwrap())
        .product()
}
