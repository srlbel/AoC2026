fn color(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!(),
    }
}

pub fn solution() {
    let program = "vvvvvv";
    let mut current_pos: i32 = 0;
    let mut total_distance: i32 = 0;

    for c in program.trim().chars() {
        let target_pos = color(c);
        let step = (target_pos - current_pos - 1).rem_euclid(6) + 1;

        total_distance += step;
        current_pos = target_pos;
    }

    println!("total distance: {}", total_distance);
}
