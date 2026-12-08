use std::fs::read_to_string;

fn main() {
    let input = read_input("input");
    let input = input.trim();
    let cs: Vec<char> = input.chars().collect();
    println!("{input}");
    println!("");
    // let lines: Vec<Vec<u8>> = input.split("\n").map(|s| s.bytes().collect()).collect();
    // let lines: Vec<Vec<u8>> = input.lines().map(|line| line.as_bytes().to_vec()).collect();
    // let lines: Vec<&[u8]> = input.lines().map(|l| l.as_bytes()).collect();
    let lines: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
    let rows = lines.len();
    let cols = lines[0].len();
    let mut num_squares = 0;
    for (i, c) in lines.iter().enumerate() {
        for (j, c) in c.iter().enumerate() {
            if *c != '#' {
                continue;
            }
            for k in 1..=cols - j {
                if (i + k) >= rows || (j + k) >= cols {
                    break;
                }
                if lines[i][j + k] == '#' && lines[i + k][j] == '#' && lines[i + k][j + k] == '#' {
                    num_squares += 1;
                    println!("{i},{j},{k} FOUND");
                } else {
                    println!("{i},{j},{k}");
                }
            }
        }
    }
    // for (idx, line) in lines.iter().enumerate() {
    //     for (idx2, bytes) in line.bytes().enumerate() {
    //         lines[idx+ 5][idx + 5];
    //     }
    // }
    println!("{lines:?}");
    println!("num_squares={num_squares}");
}

fn read_input(filename: &str) -> String {
    read_to_string(filename).expect("failed to read puzzle input")
}
