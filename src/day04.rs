/// Returns a shortest program for printing the given barcode.
///
/// When the instruction in a given position doesn't matter, '?' is used.
pub fn get_shortest_program(barcode: &str) -> Vec<char> {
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
