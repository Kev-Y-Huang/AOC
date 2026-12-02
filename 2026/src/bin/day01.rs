use std::collections::HashMap;

fn main() -> std::io::Result<()> {
    let input_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs/day01.txt");
    let input = std::fs::read_to_string(input_path)?;
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    Ok(())
}

fn counter(input: &str) -> Vec<(&str, usize)> {
    // Define counter
    let mut counter = HashMap::new();

    // Iterate over lines
    for id in input.lines() {
        *counter.entry(id).or_insert(0) += 1;
    }

    // Dict -> Vec<(id, count)>
    counter.into_iter().collect()
}

fn part1(input: &str) -> usize {
    // Dict -> Vec<(id, count)>
    let mut sorted_counts: Vec<(&str, usize)> = counter(input);

    // Sort according to count
    sorted_counts.sort_unstable_by_key(|&(_, count)| std::cmp::Reverse(count));

    // Get top 3 ids
    let top_3 = &sorted_counts[..3.min(sorted_counts.len())];

    // part1 product after casting
    top_3
        .iter()
        .map(|&(s, _)| s.trim().parse::<usize>().unwrap())
        .product()
}

fn part2(input: &str) -> usize {
    // Dict -> Vec<(id, count)>
    let mut sorted_counts: Vec<(&str, usize)> = counter(input);

    // Sort according to count
    sorted_counts.sort_unstable_by_key(|&(_, count)| count);

    // Get top 3 ids
    let top_3 = &sorted_counts[..3.min(sorted_counts.len())];

    // part1 product after casting
    top_3
        .iter()
        .map(|&(s, _)| s.trim().parse::<usize>().unwrap())
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let example = "57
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
76"; // Paste the puzzle's small example here
        assert_eq!(part1(example), 186276); // Replace 0 with the example's expected answer
    }
    
    #[test]
    fn test_part2() {
        let example = "57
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
76"; // Paste the puzzle's small example here
        assert_eq!(part2(example), 193050); // Replace 0 with the example's expected answer
    }
}

