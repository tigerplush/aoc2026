use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut sorted = input
        .lines()
        .map(|l| l.parse::<u64>().unwrap())
        .fold(HashMap::<u64, u64>::new(), |mut acc, e| {
            *acc.entry(e).or_default() += 1;
            acc
        })
        .into_iter()
        .collect::<Vec<(u64, u64)>>();
    sorted.sort_by(|(_, lhs), (_, rhs)| rhs.cmp(lhs));
    let multiply = sorted
        .iter()
        .take(3)
        .fold(1, |acc, (element, _)| acc * element);
    Some(multiply)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut sorted = input
        .lines()
        .map(|l| l.parse::<u64>().unwrap())
        .fold(HashMap::<u64, u64>::new(), |mut acc, e| {
            *acc.entry(e).or_default() += 1;
            acc
        })
        .into_iter()
        .collect::<Vec<(u64, u64)>>();
    sorted.sort_by(|(_, lhs), (_, rhs)| lhs.cmp(rhs));
    let multiply = sorted
        .iter()
        .take(3)
        .fold(1, |acc, (element, _)| acc * element);
    Some(multiply)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
