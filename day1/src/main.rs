use std::collections::HashMap;
use std::fs::read_to_string;

fn main() {
    let input = read_input("input");
    println!("{:?}", input);

    let counts = count_inputs(&input);
    println!("{:?}", counts);

    let (top3_numbers, top3_counts) = determine_top3(&counts);
    let product = top3_numbers[0] * top3_numbers[1] * top3_numbers[2];
    println!("product={}", product);

    let bot3_numbers = determine_bot3(&counts, top3_numbers, top3_counts);
    let product = bot3_numbers[0] * bot3_numbers[1] * bot3_numbers[2];
    println!("product={}", product);
}

fn read_input(filename: &str) -> Vec<String> {
    read_to_string(filename)
        .unwrap() // panic on possible file-reading errors
        .lines() // split the string into an iterator of string slices
        .map(String::from) // make each slice into a string
        .collect() // gather them together into a vector
}

fn count_inputs(input: &Vec<String>) -> HashMap<i32, i32> {
    let mut counts = HashMap::new();
    for s in input {
        let n: i32 = s.parse().unwrap();
        let count = match counts.get(&n) {
            Some(c) => c + 1,
            None => 1,
        };
        counts.insert(n, count);
    }
    counts
}

fn determine_top3(counts: &HashMap<i32, i32>) -> ([i32; 3],[i32; 3])  {
    let mut top3_numbers = [0; 3];
    let mut top3_counts = [0; 3];
    for (number, count) in counts {
        let (c0, c1, c2) = (top3_counts[0], top3_counts[1], top3_counts[2]);
        if *count < c0 && *count < c1 && *count < c2 {
            continue;
        }

        if c0 <= c1 && c0 <= c2 {
            top3_counts[0] = *count;
            top3_numbers[0] = *number;
        } else if c1 <= c0 && c1 <= c2 {
            top3_counts[1] = *count;
            top3_numbers[1] = *number;
        } else if c2 <= c0 && c2 <= c1 {
            top3_counts[2] = *count;
            top3_numbers[2] = *number;
        }
    }
    println!("{:?} {:?}", top3_numbers, top3_counts);
    (top3_numbers, top3_counts)
}

fn determine_bot3(counts: &HashMap<i32, i32>, top3_numbers: [i32; 3], top3_counts: [i32; 3]) -> [i32; 3] {
    let mut bot3_numbers = top3_numbers;
    let mut bot3_counts = top3_counts;
    for (number, count) in counts {
        let (c0, c1, c2) = (bot3_counts[0], bot3_counts[1], bot3_counts[2]);
        if *count > c0 && *count > c1 && *count > c2 {
            continue;
        }

        if c0 >= c1 && c0 >= c2 {
            bot3_counts[0] = *count;
            bot3_numbers[0] = *number;
        } else if c1 >= c0 && c1 >= c2 {
            bot3_counts[1] = *count;
            bot3_numbers[1] = *number;
        } else if c2 >= c0 && c2 >= c1 {
            bot3_counts[2] = *count;
            bot3_numbers[2] = *number;
        }
    }
    println!("{:?} {:?}", bot3_numbers, bot3_counts);
    bot3_numbers
}
