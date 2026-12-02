advent_of_code::solution!(1);
use std::collections::HashMap;

fn top_three_product(items: &[u64]) -> Option<u64> {
    let mut counts = HashMap::new();

    for &number in items {
        *counts.entry(number).or_insert(0_usize) += 1;
    }

    // Keep both the number and its count.
    let mut entries: Vec<(u64, usize)> = counts.into_iter().collect();

    entries.sort_unstable_by(|(number_a, count_a), (number_b, count_b)| {
        count_b.cmp(count_a).then_with(|| number_b.cmp(number_a))
    });

    if entries.len() < 3 {
        return None;
    }

    Some(entries.iter().take(3).map(|(number, _count)| number).product())
}

fn bottom_three_product(items: &[u64]) -> Option<u64> {
    let mut counts = HashMap::new();

    for &number in items {
        *counts.entry(number).or_insert(0_usize) += 1;
    }

    // Keep both the number and its count.
    let mut entries: Vec<(u64, usize)> = counts.into_iter().collect();

    entries.sort_unstable_by(|(number_a, count_a), (number_b, count_b)| {
        count_a.cmp(count_b).then_with(|| number_b.cmp(number_a))
    });

    if entries.len() < 3 {
        return None;
    }

    Some(entries.iter().take(3).map(|(number, _count)| number).product())
}

pub fn part_one(input: &str) -> Option<u64> {
    let items: Vec<u64> = input
        .lines()
        .map(|line| line.parse::<u64>().expect("each line must be a valid u64"))
        .collect();
    top_three_product(&items)
}

pub fn part_two(input: &str) -> Option<u64> {
     let items: Vec<u64> = input
        .lines()
        .map(|line| line.parse::<u64>().expect("each line must be a valid u64"))
        .collect();
    bottom_three_product(&items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
