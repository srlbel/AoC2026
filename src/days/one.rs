use std::collections::HashMap;

pub fn solution() {
    let list: [i32; 22] = [
        57, 57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ];
    let mut map: HashMap<i32, i32> = HashMap::new();

    for k in list.iter() {
        if !map.contains_key(k) {
            map.insert(*k, 1);
        } else {
            let current_value = map.get(k).unwrap();
            map.insert(*k, current_value + 1);
        }
    }

    let mut sorted_map: Vec<_> = map.iter().collect();
    sorted_map.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    println!("top 3 numbers:");
    for i in 0..3 {
        println!("{}: {} time(s)", sorted_map[i].0, sorted_map[i].1);
    }
}
