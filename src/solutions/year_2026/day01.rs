use counter::Counter;

use crate::AocSolution;

pub struct Day01;

fn parse_input(input: &str) -> Vec<usize> {
    input
        .lines()
        .map(|num| num.parse::<usize>().unwrap())
        .collect()
}

impl AocSolution for Day01 {
    fn part1(&self, input: &str) -> String {
        let counts = parse_input(input).into_iter().collect::<Counter<usize>>();
        let mut counts: Vec<(usize, usize)> = counts.into_iter().collect();
        counts.sort_by_key(|x| x.1);
        counts
            .iter()
            .rev()
            .take(3)
            .map(|x| x.0)
            .product::<usize>()
            .to_string()
    }

    fn part2(&self, input: &str) -> String {
        let counts = parse_input(input).into_iter().collect::<Counter<usize>>();
        let mut counts: Vec<(usize, usize)> = counts.into_iter().collect();
        counts.sort_by_key(|x| x.1);
        counts
            .iter()
            .take(3)
            .map(|x| x.0)
            .product::<usize>()
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1_example() {
        assert_eq!(Day01.part1(EXAMPLE), "186276");
    }

    #[test]
    fn test_part1_full() {
        let input = crate::get_input_for_day(2026, 1).expect("Failed to get input");
        assert_eq!(Day01.part1(&input), "134626765");
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(Day01.part2(EXAMPLE), "193050");
    }

    #[test]
    fn test_part2_full() {
        let input = crate::get_input_for_day(2026, 1).expect("Failed to get input");
        assert_eq!(Day01.part2(&input), "220355787");
    }
}
