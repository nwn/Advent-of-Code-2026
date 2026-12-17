use aoc_2026::common::read_line;

fn main() {
    let seed_line = read_line();
    let start_line = read_line();
    let length_line = read_line();

    let seed = seed_line.strip_prefix("Seed: ").expect("Invalid seed line");
    let pw_start = start_line.strip_prefix("Password start: ")
        .expect("Invalid password start line")
        .parse::<usize>()
        .unwrap() - 1;
    let pw_length = length_line.strip_prefix("Password length: ")
        .expect("Invalid password length line")
        .parse::<usize>()
        .unwrap();

    let sequence = compute_up_to(seed.as_bytes(), pw_start + pw_length);
    let sequence_str = String::from_utf8(sequence).unwrap();
    let password = &sequence_str[pw_start..(pw_start + pw_length)];
    println!("{password}");
}

fn compute_up_to(seed: &[u8], len: usize) -> Vec<u8> {
    let mut seq = seed.to_vec();
    for step in 1.. {
        let start = step - 1;
        let end = start + step;
        let prev_end = seq.len();
        seq.extend_from_within(start..end);
        seq[prev_end..].reverse();

        if seq.len() >= len {
            break;
        }
    }
    seq
}
