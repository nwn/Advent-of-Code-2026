use aoc_2026::common::read_lines;

fn main() {
    let barcode = read_lines().reduce(|acc, line| acc + &line).unwrap_or_default();
    let instructions = get_shortest_program(&barcode).len();
    println!("{instructions}");
}

fn get_shortest_program(barcode: &str) -> Vec<char> {
    // Try programs of increasing length
    'prog_len: for program_len in 1..=barcode.len() {
        // For the given length, try building a program that, repeated, gives the barcode.
        let mut program = vec!['?'; program_len];
        for (idx, colour) in barcode.chars().enumerate() {
            if colour == '?' {
                continue;
            }
            let instruction = &mut program[idx % program_len];
            match instruction {
                '?' => *instruction = colour,
                _ if *instruction == colour => (),
                _ => continue 'prog_len,
            }
        }
        return program;
    }
    unreachable!("The longest possible program is the length of the barcode");
}
