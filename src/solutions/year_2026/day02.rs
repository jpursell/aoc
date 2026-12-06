use crate::AocSolution;
use std::collections::HashMap;

pub struct Day02;

const NCOLORS: usize = 6;

fn parse(colors: &str) -> Vec<usize> {
    let to_val = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let colors = colors.trim();
    let mut out: Vec<usize> = colors.chars().map(|x| to_val[&x]).collect();
    out.insert(0, 0);
    out
}

impl AocSolution for Day02 {
    fn part1(&self, input: &str) -> String {
        parse(input)
            .windows(2)
            .map(|x| {
                if x[1] > x[0] {
                    x[1] - x[0]
                } else {
                    x[1] + NCOLORS - x[0]
                }
            })
            .sum::<usize>()
            .to_string()
    }

    fn part2(&self, _input: &str) -> String {
        "Not implemented".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r"obbvb";

    #[test]
    fn test_part1_example() {
        assert_eq!(Day02.part1(EXAMPLE), "16");
    }

    #[test]
    fn test_part1_full() {
        let input = crate::get_input_for_day(2026, 02).expect("Failed to get input");
        assert_eq!(Day02.part1(&input), "3384");
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(Day02.part2(EXAMPLE), "REPLACE_WITH_PART2_EXAMPLE_RESULT");
    }

    #[test]
    fn test_part2_full() {
        let input = crate::get_input_for_day(2026, 02).expect("Failed to get input");
        assert_eq!(Day02.part2(&input), "REPLACE_WITH_PART2_FULL_RESULT");
    }
}
