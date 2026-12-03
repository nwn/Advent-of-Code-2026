use aoc_2026::common::read_line;
use aoc_2026::day02::{position_to_colour, positive_distance};

fn main() {
    let program = read_line();

    let mut pos = 0;
    for colour in program.chars() {
        let cur_colour = position_to_colour(pos);

        let adv_dist = positive_distance(cur_colour, colour);
        pos += adv_dist;
    }

    println!("{pos}");
}
