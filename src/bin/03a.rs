use aoc_2026::common::parse_grid;

fn main() {
    let grid = parse_grid();

    let mut count = 0;
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            for s in 1..grid.height() {
                let x0 = x;
                let y0 = y;
                let x1 = x + s;
                let y1 = y + s;

                let top_left = grid.get(x0, y0) == Some(&b'#');
                let top_right = grid.get(x1, y0) == Some(&b'#');
                let bottom_left = grid.get(x0, y1) == Some(&b'#');
                let bottom_right = grid.get(x1, y1) == Some(&b'#');

                if top_left && top_right && bottom_left && bottom_right {
                    count += 1;
                }
            }
        }
    }

    println!("{count}");
}
