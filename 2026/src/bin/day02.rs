use std::collections::HashMap;

fn main() -> std::io::Result<()> {
    let input_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs/day02.txt");
    let input = std::fs::read_to_string(input_path)?;
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    Ok(())
}

fn make_ch_to_idx_map(input: &str) -> HashMap<char, usize> {
    // Create map from char to index where it occurs
    input
        .chars()
        .enumerate()
        .map(|(idx, ch)| (ch, idx))
        .collect()
}

fn compute_dist(ch_to_idx_map: HashMap<char, usize>, chars: Vec<char>) -> usize {
    let mut dist: usize = 0;
    for ch in chars {
        // Computes hop size from current position (dist) to next occurrence of ch
        let diff: usize = 6 + ch_to_idx_map[&ch] - dist % 6;
        if diff > 6 {
            dist += diff - 6;
        } else {
            dist += diff;
        }
    }
    dist
}

fn part1(input: &str) -> usize {
    let ch_to_idx_map: HashMap<char, usize> = make_ch_to_idx_map("roygbv");
    compute_dist(ch_to_idx_map, input.chars().collect())
}

fn part2(input: &str) -> usize {
    let ch_to_idx_map: HashMap<char, usize> = make_ch_to_idx_map("roygbv");

    // Sort input based on roygbv ordering of chars
    let mut sorted_chars: Vec<char> = input.chars().collect();
    sorted_chars.sort_unstable_by_key(|ch| (6 - ch_to_idx_map[ch]) % 6);

    compute_dist(ch_to_idx_map, sorted_chars)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }
    
    #[test]
    fn test_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}

