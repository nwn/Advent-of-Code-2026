use aoc_2026::common::read_lines;
use aoc_2026::common::geometry::Point2;
use std::collections::HashSet;

fn main() {
    let mut trees = vec![];

    for (y, line) in read_lines().enumerate() {
        for (x, cell) in line.bytes().enumerate() {
            if cell == b'#' {
                trees.push(Point2::new(x as i32, y as i32));
            }
        }
    }
    let tree_set: HashSet<_> = trees.iter().copied().collect();

    let mut square_count = 0;
    for (idx, top_left) in trees.iter().copied().enumerate() {
        for &top_right in &trees[idx+1 ..] {
            // Skip any entries that are not strictly to the right of `top_left` to avoid
            // double-counting.
            if top_right.x <= top_left.x { continue; }

            let top_edge = top_right - top_left;
            let side_edge = top_edge.rotate_cw();
            let bottom_left = top_left + side_edge;
            let bottom_right = top_right + side_edge;
            if tree_set.contains(&bottom_left) && tree_set.contains(&bottom_right) {
                square_count += 1;
            }
        }
    }

    println!("{square_count}");
}

use aoc_2026::common::parse_grid;

fn _main_brute_force() {
    let grid = parse_grid();

    let mut count = 0;
    for y0 in 0..grid.height() {
        for x0 in 0..grid.width() {
            for y1 in y0..grid.height() {
                for x1 in (x0 + 1)..grid.width() {
                    let top_left = grid.get(x0, y0) == Some(&b'#');
                    let top_right = grid.get(x1, y1) == Some(&b'#');

                    let xd = x1 - x0;
                    let yd = y1 - y0;
                    let bottom_left = grid.get(x0.wrapping_sub(yd), y0 + xd) == Some(&b'#');
                    let bottom_right = grid.get(x1.wrapping_sub(yd), y1 + xd) == Some(&b'#');

                    if top_left && top_right && bottom_left && bottom_right {
                        count += 1;
                    }
                }
            }
        }
    }

    println!("{count}");
}
