pub type Pos = usize;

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

/// Converts a position in the sequence to its colour (char).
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

/// Returns the positive distance from the `from` colour to the next instance of the `to` colour.
pub fn positive_distance(from: char, to: char) -> Pos {
    let from = colour_to_position(from);
    let to = colour_to_position(to);
    // This formula will ensure that moving to the next instance of the current colour (i.e. `from`
    // equals `to`) will have distance NUM_COLOURS instead of 0.
    ((to + NUM_COLOURS - 1 - from) % NUM_COLOURS) + 1
}
