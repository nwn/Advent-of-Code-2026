use aoc_2026::common::parse_grid;

fn main() {
    let grid = parse_grid();

    let mut count = 0;
    for y in 0..grid.height() {
        for x0 in 0..grid.width() {
            for x1 in (x0 + 1)..grid.width() {
                let y0 = y;
                let y1 = y + (x1 - x0);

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
