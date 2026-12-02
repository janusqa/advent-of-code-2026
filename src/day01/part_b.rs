use std::collections::HashMap;

pub fn part_b(contents: &str) -> u64 {
    let mut counts: HashMap<&str, u32> = HashMap::new();

    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        *counts.entry(line).or_insert(0) += 1;
    }

    let mut sorted: Vec<(&str, u32)> = counts.into_iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(&b.1)); // b before a = descending

    // print the results
    let answer = sorted
        .iter()
        .take(3)
        .map(|&(line, _)| line.trim().parse::<u64>().expect("line is not a number"))
        .product();

    return answer;
}
