use std::collections::HashMap;
use std::io::{self, BufRead};

fn main() {
    let mut freq = HashMap::new();
    let stdin = io::stdin();

    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let num = line.trim().parse::<i32>().unwrap();

        let count = freq.entry(num).or_insert(0);
        *count += 1;
    }

    let mut entries: Vec<_> = freq.into_iter().collect();

    entries.sort_by_key(|a| std::cmp::Reverse(a.1));

    println!("{:?}", entries[0].0 * entries[1].0 * entries[2].0);
    println!(
        "{:?}",
        entries[entries.len() - 1].0 * entries[entries.len() - 2].0 * entries[entries.len() - 3].0
    );
}
