#[derive(Clone, Default)]
pub struct Grid<T> {
    data: Vec<T>,
    width: usize,
    height: usize,
}

impl<T> Grid<T> {
    pub fn new() -> Self {
        Grid {
            data: vec![],
            width: 0,
            height: 0,
        }
    }

    pub fn from_data<R>(row_iter: R) -> Result<Self, ()>
    where
        R: Iterator<Item: Iterator<Item = T>>,
    {
        let mut data = vec![];
        let mut width = None;
        let mut height = 0;
        for row in row_iter {
            height += 1;
            let mut row_width = 0;
            for cell in row {
                row_width += 1;
                data.push(cell);
            }
            if let Some(expected_width) = width {
                if row_width != expected_width {
                    return Err(());
                }
            } else {
                width = Some(row_width);
            }
        }
        Ok(Grid {
            data,
            width: width.unwrap_or(0),
            height,
        })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    fn coord_to_index(&self, x: usize, y: usize) -> Option<usize> {
        (x < self.width && y < self.height).then(|| y * self.width + x)
    }

    pub fn get(&self, x: usize, y: usize) -> Option<&T> {
        self.coord_to_index(x, y).map(|index| &self.data[index])
    }

    pub fn get_mut(&mut self, x: usize, y: usize) -> Option<&mut T> {
        self.coord_to_index(x, y).map(|index| &mut self.data[index])
    }

    pub fn flip_horizontal(&mut self) {
        for y in 0..self.height() {
            for x in 0..(self.width() / 2) {
                let x_inv = self.width() - x - 1;
                let index_a = self.coord_to_index(x, y).unwrap();
                let index_b = self.coord_to_index(x_inv, y).unwrap();
                self.data.swap(index_a, index_b);
            }
        }
    }

    pub fn flip_vertical(&mut self) {
        for y in 0..(self.height() / 2) {
            for x in 0..self.width() {
                let y_inv = self.height() - y - 1;
                let index_a = self.coord_to_index(x, y).unwrap();
                let index_b = self.coord_to_index(x, y_inv).unwrap();
                self.data.swap(index_a, index_b);
            }
        }
    }
}

impl<T: Clone> Grid<T> {
    pub fn flip_diagonal(&mut self) {
        let mut new_data = vec![];
        new_data.reserve_exact(self.data.len());
        for x in 0..self.width() {
            for y in 0..self.height() {
                new_data.push(self.get(x, y).unwrap().clone());
            }
        }
        std::mem::swap(&mut self.width, &mut self.height);
        std::mem::swap(&mut self.data, &mut new_data);
    }
}
