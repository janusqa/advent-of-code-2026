use std::collections::HashMap;

pub fn part_a(contents: &str) -> i32 {
    // let waypoints: HashMap<char, u32> =
    //     HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    // let len = waypoints.len() as u32;
    let len = 6;
    let mut distance = 0;
    let mut pos = 0;

    for c in contents.trim().chars() {
        // let next_pos = *waypoints.get(&c).expect("unknown waypoint");
        let next_pos = waypoint_index(c);

        if next_pos <= pos {
            distance += (len - pos) + next_pos
        } else {
            distance += next_pos - pos
        }

        pos = next_pos;
    }

    distance as i32
}

fn waypoint_index(c: char) -> u32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unknown waypoint: {c}"),
    }
}

fn modulo(index: i64, wrap_at: i64, start_at: i64) -> i64 {
    if start_at == 0 {
        index.rem_euclid(wrap_at)
    } else {
        (index - 1).rem_euclid(wrap_at) + 1
    }
}
