use aoc_2026::common::read_line;
use aoc_2026::day02::{NUM_COLOURS, colour_to_position, position_to_colour, positive_distance};

fn main() {
    let program = read_line();

    // Count how many instructions of each colour we have.
    let mut colour_counts = [0; NUM_COLOURS];
    for colour in program.chars() {
        colour_counts[colour_to_position(colour)] += 1;
    }

    // This is the order in which we will apply the colours to maximize the distance covered by the
    // program. Since we start on 'r', we will greedily move NUM_COLOURS to each 'r' as much as we
    // can. After that, our best option is to go to 'v' with distance NUM_COLOURS-1, and then
    // repeat 'v' to get NUM_COLOURS again thereafter. We repeat this process through all of the
    // possible colours.
    const MAXIMIZING_COLOUR_ORDER: [char; NUM_COLOURS] = [
        'r', 'v', 'b', 'g', 'y', 'o',
    ];

    let mut pos = 0;
    for target_colour in MAXIMIZING_COLOUR_ORDER {
        let count = colour_counts[colour_to_position(target_colour)];
        if count > 0 {
            // The first step is possibly shorter, dependening on our current_colour.
            let current_colour = position_to_colour(pos);
            pos += positive_distance(current_colour, target_colour);

            // Subsequent steps are all distance NUM_COLOURS.
            pos += (count - 1) * NUM_COLOURS;
        }
    }

    println!("{pos}");
}
