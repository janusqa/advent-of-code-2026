use std::collections::HashMap;

use crate::day02::part_a::part_a;

pub fn part_b(contents: &str) -> i32 {
    // let waypoints: HashMap<char, usize> =
    //     HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let order = "rvbgyo";
    let mut prog: Vec<char> = contents.trim().chars().collect();

    prog.sort_by_key(|&c| order.find(c).unwrap());

    return part_a(&prog.iter().collect::<String>());
}
