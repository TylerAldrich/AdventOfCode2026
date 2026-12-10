use crate::parser::parse_file_from_day;

enum Space {
    Tree,
    Land,
}

impl From<char> for Space {
    fn from(value: char) -> Self {
        match value {
            '#' => Space::Tree,
            '.' => Space::Land,
            _ => panic!("Invalid character: {}", value),
        }
    }
}

struct Map {
    spaces: Vec<Vec<Space>>,
    max_y: usize,
    max_x: usize,
}

impl Map {
    fn new(lines: Vec<String>) -> Self {
        let mut rows = Vec::new();
        let mut max_y = 0;
        for line in lines {
            let mut row = Vec::new();
            for c in line.chars() {
                row.push(Space::from(c));
            }
            max_y = max_y.max(row.len() - 1);
            rows.push(row);
        }
        let max_x = rows.len() - 1;

        Map {
            spaces: rows,
            max_y,
            max_x,
        }
    }

    fn count_squares(&self) -> usize {
        let mut total_squares = 0;
        for x in 0..self.max_x {
            for y in 0..self.max_y {
                total_squares += self.count_squares_at(x, y);
            }
        }
        total_squares
    }

    fn count_squares_at(&self, x: usize, y: usize) -> usize {
        let mut count = 0;
        let mut square_length = 1;
        while x + square_length <= self.max_x && y + square_length <= self.max_y {
            match (
                &self.spaces[x][y],
                &self.spaces[x][y + square_length],
                &self.spaces[x + square_length][y],
                &self.spaces[x + square_length][y + square_length],
            ) {
                (&Space::Tree, &Space::Tree, &Space::Tree, &Space::Tree) => count += 1,
                _ => (),
            }
            square_length += 1;
        }
        count
    }

    fn count_rotated_squares(&self) -> usize {
        let mut total_squares = 0;
        for x in 0..self.max_x {
            for y in 0..self.max_y {
                total_squares += self.count_rotated_squares_at(x, y);
            }
        }
        total_squares
    }

    fn count_rotated_squares_at(&self, x: usize, y: usize) -> usize {
        let mut count = 0;
        let mut square_length = 1;
        while x + square_length <= self.max_x && y + square_length <= self.max_y {
            for rotation in 0..square_length {
                match (
                    &self.spaces[x][y + rotation],
                    &self.spaces[x + rotation][y + square_length],
                    &self.spaces[x + square_length - rotation][y],
                    &self.spaces[x + square_length][y + square_length - rotation],
                ) {
                    (&Space::Tree, &Space::Tree, &Space::Tree, &Space::Tree) => count += 1,
                    _ => (),
                }
            }
            square_length += 1;
        }

        count
    }
}

pub(crate) fn solution1(is_test: bool) -> usize {
    let input = parse_file_from_day(3, is_test);
    let map = Map::new(input);
    map.count_squares()
}

pub(crate) fn solution2(is_test: bool) -> usize {
    let input = parse_file_from_day(3, is_test);
    let map = Map::new(input);
    map.count_rotated_squares()
}
