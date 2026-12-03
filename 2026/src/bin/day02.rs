use std::collections::HashMap;

fn main() -> std::io::Result<()> {
    let input_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs/day02.txt");
    let input = std::fs::read_to_string(input_path)?;
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    Ok(())
}

const COLOR_ORDER: &str = "roygbv";

fn color_positions() -> HashMap<char, usize> {
    // Produce map from char to index in COLOR_ORDER
    COLOR_ORDER
        .chars()
        .enumerate()
        .map(|(position, color)| (color, position))
        .collect()
}

fn travel_distance(
    color_positions: &HashMap<char, usize>,
    colors: impl IntoIterator<Item = char>,
) -> usize {
    // Given map from color to index in waypoints AND given the color waypoints in the program input
    // compute the distance travelable
    let wheel_size = color_positions.len();
    let mut total_distance = 0;
    for color in colors {
        // Get relative position in the color order
        let current_position = total_distance % wheel_size;
        // Get relative position of next waypoint
        let next_position = color_positions[&color];
        let distance = (next_position + wheel_size - current_position) % wheel_size;

        // Moving to the same color requires a full revolution.
        total_distance += if distance == 0 { wheel_size } else { distance };
    }
    total_distance
}

fn part1(input: &str) -> usize {
    // Prompt: What is distance traveled assuming starting at `r` and having to hop to next waypoint
    // given waypoint order is input
    travel_distance(&color_positions(), input.trim().chars())
}

fn part2(input: &str) -> usize {
    // Prompt: What is the max distance travelable if you are allowed to visit the waypoints in
    // input in any given order? 
    let color_positions = color_positions();
    let wheel_size = color_positions.len();
    let mut colors: Vec<char> = input.trim().chars().collect();

    // Visit red first, then reverse wheel order to maximize forward travel.
    // Grouping repeated colors makes each repeat require a full revolution.
    colors.sort_unstable_by_key(|color| (wheel_size - color_positions[color]) % wheel_size);

    travel_distance(&color_positions, colors)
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
