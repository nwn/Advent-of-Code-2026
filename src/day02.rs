pub type Pos = u64;

pub const NUM_COLOURS: Pos = 6;

/// Converts a colour (char) to its position in the sequence, modulo 6.
pub fn colour_to_position(colour: char) -> Pos {
    match colour {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid colour '{}'", colour),
    }
}

/// Converts a colour (byte) to its position in the sequence, modulo 6.
pub fn position_to_colour(pos: Pos) -> char {
    match pos % NUM_COLOURS {
        0 => 'r',
        1 => 'o',
        2 => 'y',
        3 => 'g',
        4 => 'b',
        5 => 'v',
        _ => unreachable!(),
    }
}
