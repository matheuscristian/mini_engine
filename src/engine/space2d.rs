#[derive(Debug, Clone)]
pub struct Space2D {
    width: usize,
    height: usize,
    matrix: Vec<Vec<char>>,
}

impl Space2D {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            matrix: vec![vec!['-'; width]; height],
        }
    }

    pub fn draw(&mut self, x: usize, y: usize, c: char) -> () {
        assert!(x < self.width);
        assert!(y < self.height);

        self.matrix[y][x] = c;
    }

    pub fn reset(&mut self) -> () {
        for y in 0..self.height {
            for x in 0..self.width {
                self.matrix[y][x] = '-';
            }
        }
    }

    pub fn matrix(&self) -> &Vec<Vec<char>> {
        &self.matrix
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }
}
