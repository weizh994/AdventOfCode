use std::io;
fn distance(from: char, to: char) -> usize {
    let seq = "roygbv";
    let start = seq.find(from).unwrap();
    let target = seq.find(to).unwrap();

    (target + 5 - start) % 6 + 1
}
fn main() {
    let mut init = 'r';
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();

    let mut chars: Vec<char> = input.trim().chars().collect();
    let mut dist = 0;
    for &curr in &chars {
        let d = distance(init, curr);
        dist += d;
        init = curr;
    }
    println!("{:?}", dist);
    init = 'r';
    dist = 0;
    while !chars.is_empty() {
        let (index, &next) = chars
            .iter()
            .enumerate()
            .max_by_key(|&(_, c)| distance(init, *c))
            .unwrap();
        let d = distance(init, next);
        dist += d;
        init = chars.remove(index);
    }
    println!("{:?}", dist);
}
