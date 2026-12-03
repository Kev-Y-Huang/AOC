use std::collections::HashMap;

fn main() -> std::io::Result<()> {
    let input_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs/day01.txt");
    let input = std::fs::read_to_string(input_path)?;
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    Ok(())
}

// Return IDs from least to most frequent.
fn ids_by_frequency(input: &str) -> Vec<usize> {
    // Map from ID to frequency
    let mut counts = HashMap::new();
    for line in input.lines() {
        let id = line.trim().parse::<usize>().expect("expected a numeric ID");
        *counts.entry(id).or_insert(0) += 1;
    }

    // Map -> list of (ID, count) tuples -> sorted list of tuples -> sorted list of IDs
    let mut counts: Vec<_> = counts.into_iter().collect();
    counts.sort_unstable_by_key(|&(_, count)| count);
    counts.into_iter().map(|(id, _)| id).collect()
}

fn part1(input: &str) -> usize {
    // Prompt: return product of 3 ids with highest frequency in the input
    ids_by_frequency(input).into_iter().rev().take(3).product()
}

fn part2(input: &str) -> usize {
    // Prompt: return product of 3 ids with lowest frequency in the input
    ids_by_frequency(input).into_iter().take(3).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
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
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
