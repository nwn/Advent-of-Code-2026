use aoc_2026::common::read_lines;
use std::collections::HashSet;

use aoc_2026::common::parse_grid;

fn main_brute_force() {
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

fn main() {
    let mut trees = vec![];

    for (y, line) in read_lines().enumerate() {
        for (x, cell) in line.bytes().enumerate() {
            if cell == b'#' {
                trees.push(Pos2 { x: x as i32, y: y as i32 });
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

#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
struct Pos2<T> {
    pub x: T,
    pub y: T,
}

impl<T> Pos2<T> {
    pub fn new(x: T, y: T) -> Pos2<T> {
        Pos2 { x, y }
    }
}

impl<T: std::ops::Neg<Output = T>> Pos2<T> {
    /// Rotates the given position by 90 degress clockwise.
    ///
    /// Note that the clockwise direction is assuming the X-axis points right and the Y-axis points
    /// down, as is the typical coordinate system on computer screens. In the standard mathematical
    /// coordinate system, where the Y-axis points up, this would be considered a counter-clockwise
    /// rotation.
    pub fn rotate_cw(self) -> Pos2<T> {
        Pos2 {
            x: -self.y,
            y: self.x,
        }
    }
}

impl<T: Default> Pos2<T> {
    pub fn origin() -> Pos2<T> {
        Default::default()
    }
}

impl<S, T: std::ops::Add<S>> std::ops::Add<Pos2<S>> for Pos2<T> {
    type Output = Pos2<T::Output>;

    fn add(self, rhs: Pos2<S>) -> Self::Output {
        Pos2 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl<S, T: std::ops::Sub<S>> std::ops::Sub<Pos2<S>> for Pos2<T> {
    type Output = Pos2<T::Output>;

    fn sub(self, rhs: Pos2<S>) -> Self::Output {
        Pos2 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}
