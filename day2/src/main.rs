use std::fs::read_to_string;

fn main() {
    println!("Hello, world!");
    let input = read_input("input");
    let input = input.trim();

    let mut position = 'r';
    let mut total_distance = 0;
    for next in input.chars() {
        let dist = calc_distance(position, next);
        println!("{position}->{next} {dist}");
        total_distance += dist;
        position = next;
    }
    println!("Distance {}", total_distance);

    let rearranged_distance = input.chars().count() * 6 - 5;
    println!("Rearranged distance {rearranged_distance}");
}

fn read_input(filename: &str) -> String {
    read_to_string(filename).unwrap() // panic on possible file-reading errors
}

fn calc_distance(position: char, next: char) -> i32 {
    if next == position {
        return 6;
    }

    let p1 = to_num(position);
    let p2 = to_num(next);
    modulo(p2 - p1, 6)
}

fn to_num(pos: char) -> i32 {
    match pos {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => panic!("Invalid pos: {}", pos),
    }
}

fn modulo(a: i32, b: i32) -> i32 {
    ((a % b) + b) % b
}
