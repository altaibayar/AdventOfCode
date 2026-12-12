pub fn run() {
    let _input1 = "\
Seed: abcde
Password start: 60
Password length: 8";

    let _input2 = "\
Seed: wfcvhqpj
Password start: 1673
Password length: 16";

    let mut lines = _input2.lines();

    let seed = lines.next().unwrap().trim_start_matches("Seed: ");
    let start: usize = lines
        .next()
        .unwrap()
        .trim_start_matches("Password start: ")
        .parse()
        .unwrap();
    let length: usize = lines
        .next()
        .unwrap()
        .trim_start_matches("Password length: ")
        .parse()
        .unwrap();

    let mut chars: Vec<char> = seed.chars().collect();

    let target = start + length - 1;
    let mut n = 1;

    while chars.len() < target {
        let part: Vec<char> = chars[n - 1..2 * n - 1].iter().rev().cloned().collect();
        chars.extend(part);
        n += 1;
    }

    let from = start - 1;
    let password: String = chars[from..from + length].iter().collect();
    println!("{}", password);
}
