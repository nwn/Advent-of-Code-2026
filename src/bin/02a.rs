use aoc_2026::common::read_line;
use aoc_2026::day02::{NUM_COLOURS, colour_to_position};

fn main() {
    let program = read_line();

    let mut pos = 0;
    for colour in program.trim().chars() {
        let cur_colour = pos % NUM_COLOURS;
        let next_colour = colour_to_position(colour);

        // Calculate the distance to the next instance of the given colour. This formula will
        // ensure that moving to the next instance of the current colour will be distance
        // NUM_COLOURS instead of 0.
        let adv_dist = ((next_colour + NUM_COLOURS - 1 - cur_colour) % NUM_COLOURS) + 1;
        pos += adv_dist;
    }

    println!("{pos}");
}
