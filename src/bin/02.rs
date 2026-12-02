advent_of_code::solution!(2);

#[derive(Clone, Copy, Debug)]
enum Waypoints {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoints {
    fn distance(&self, other: &Waypoints) -> u64 {
        match self {
            Waypoints::Red => match other {
                Waypoints::Red => 6,
                Waypoints::Orange => 1,
                Waypoints::Yellow => 2,
                Waypoints::Green => 3,
                Waypoints::Blue => 4,
                Waypoints::Violet => 5,
            },
            Waypoints::Orange => match other {
                Waypoints::Red => 5,
                Waypoints::Orange => 6,
                Waypoints::Yellow => 1,
                Waypoints::Green => 2,
                Waypoints::Blue => 3,
                Waypoints::Violet => 4,
            },
            Waypoints::Yellow => match other {
                Waypoints::Red => 4,
                Waypoints::Orange => 5,
                Waypoints::Yellow => 6,
                Waypoints::Green => 1,
                Waypoints::Blue => 2,
                Waypoints::Violet => 3,
            },
            Waypoints::Green => match other {
                Waypoints::Red => 3,
                Waypoints::Orange => 4,
                Waypoints::Yellow => 5,
                Waypoints::Green => 6,
                Waypoints::Blue => 1,
                Waypoints::Violet => 2,
            },
            Waypoints::Blue => match other {
                Waypoints::Red => 2,
                Waypoints::Orange => 3,
                Waypoints::Yellow => 4,
                Waypoints::Green => 5,
                Waypoints::Blue => 6,
                Waypoints::Violet => 1,
            },
            Waypoints::Violet => match other {
                Waypoints::Red => 1,
                Waypoints::Orange => 2,
                Waypoints::Yellow => 3,
                Waypoints::Green => 4,
                Waypoints::Blue => 5,
                Waypoints::Violet => 6,
            },
        }
    }
}

impl TryFrom<char> for Waypoints {
    type Error = ();
    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoints::Red),
            'o' => Ok(Waypoints::Orange),
            'y' => Ok(Waypoints::Yellow),
            'g' => Ok(Waypoints::Green),
            'b' => Ok(Waypoints::Blue),
            'v' => Ok(Waypoints::Violet),
            _ => Err(()),
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut waypoints = parse_input(input);
    waypoints.insert(0, Waypoints::Red);
    Some(
        waypoints
            .windows(2)
            .map(|waypoint| waypoint[0].distance(&waypoint[1]))
            .sum(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut waypoints = parse_input(input);

    waypoints.insert(0, Waypoints::Red);

    for index in 0..waypoints.len() {
        let current = waypoints[index];
        waypoints[index + 1..]
            .sort_by(|lhs, rhs| current.distance(rhs).cmp(&current.distance(lhs)));
    }

    Some(
        waypoints
            .windows(2)
            .map(|waypoint| waypoint[0].distance(&waypoint[1]))
            .sum(),
    )
}

fn parse_input(input: &str) -> Vec<Waypoints> {
    input
        .chars()
        .filter_map(|c| Waypoints::try_from(c).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one("roygbv");
        assert_eq!(result, Some(11));
        let result = part_one("vbgyor");
        assert_eq!(result, Some(30));
        let result = part_one("vvvvvv");
        assert_eq!(result, Some(35));
    }

    #[test]
    fn test_part_two() {
        let result = part_two("rybryb");
        assert_eq!(result, Some(32));
        let result = part_two("vrvbvg");
        assert_eq!(result, Some(33));
        let result = part_two("groovyyoyo");
        assert_eq!(result, Some(55));
        let result = part_two("roygbvroygbvroygbv");
        assert_eq!(result, Some(103));
    }
}
