use std::collections::HashSet;

// this one fails the 5 * 5 grid, the other cases are correct.
fn squares(map: &[&str]) -> i32 {
    let mut trees: HashSet<(i32, i32)> = HashSet::new();

    for (y, row) in map.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if ch == '#' {
                trees.insert((x as i32, y as i32));
            }
        }
    }

    let points: Vec<(i32, i32)> = trees.iter().copied().collect();
    let mut count = 0;

    for i in 0..points.len() {
        let (x1, y1) = points[i];
        for j in (i + 1)..points.len() {
            let (x2, y2) = points[j];

            let dx = x2 - x1;
            let dy = y2 - y1;

            let c = (x1 - dy, y1 + dx);
            let d = (x2 - dy, y2 + dx);

            if trees.contains(&c) && trees.contains(&d) {
                count += 1;
            }

            let c = (x1 + dy, y1 - dx);
            let d = (x2 + dy, y2 - dx);

            if trees.contains(&c) && trees.contains(&d) {
                count += 1;
            }
        }
    }

    count / 4
}

pub fn solution() {
    let map1 = ["#...#", ".....", ".....", ".....", "#...#"];
    let map2 = ["#..#", ".##.", ".##.", "#..#"];
    let map5 = ["#.#.#", ".....", "#.#.#", "....."];
    let map30 = ["#####", "#####", "#####", "#####", "#####"];

    println!("result 1: {}", squares(&map1));
    println!("result 2: {}", squares(&map2));
    println!("result 5: {}", squares(&map5));
    println!("result 30: {}", squares(&map30));
}
