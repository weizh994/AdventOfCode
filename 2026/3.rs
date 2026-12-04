use std::collections::HashSet;
use std::io::{self, BufRead};

fn count_rotated_squares(map: &[Vec<char>]) -> usize {
    let mut points = HashSet::new();

    for (i, row) in map.iter().enumerate() {
        for (j, &ch) in row.iter().enumerate() {
            if ch == '#' {
                points.insert((i as i64, j as i64));
            }
        }
    }

    let mut count = 0;

    for &(i, j) in &points {
        for &(x, y) in &points {
            let dx = x - i;
            let dy = y - j;

            if dx <= 0 || dy < 0 {
                continue;
            }

            let c = (x - dy, y + dx);
            let d = (i - dy, j + dx);

            if points.contains(&c) && points.contains(&d) {
                count += 1;
            }
        }
    }

    count
}
fn count_squares(map: &[Vec<char>]) -> usize {
    let rows = map.len();
    let cols = map[0].len();
    let mut count = 0;

    for i in 0..rows {
        for j in 0..cols {
            if map[i][j] != '#' {
                continue;
            }

            let max_n = (rows - i).min(cols - j);

            for n in 1..max_n {
                if map[i + n][j] == '#' && map[i][j + n] == '#' && map[i + n][j + n] == '#' {
                    count += 1;
                }
            }
        }
    }

    count
}
fn main() {
    let stdin = io::stdin();
    let mut map: Vec<Vec<char>> = Vec::new();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        map.push(line.chars().collect());
    }

    println!("{}", count_squares(&map));
    println!("{}", count_rotated_squares(&map));
}
