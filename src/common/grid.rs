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

    pub fn get(&self, x: usize, y: usize) -> Option<&T> {
        (x < self.width && y < self.height).then(|| &self.data[y * self.width + x])
    }

    pub fn get_mut(&mut self, x: usize, y: usize) -> Option<&mut T> {
        (x < self.width && y < self.height).then(|| &mut self.data[y * self.width + x])
    }
}
