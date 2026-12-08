use crate::parser::parse_file_from_day;
use std::cmp::Reverse;

#[derive(Clone, Copy, Debug)]
enum Position {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Position {
    fn distance(&self, other: &Position) -> i32 {
        let result = (*other as i32) - (*self as i32);
        if result <= 0 {
            6 - (result * -1)
        } else {
            result
        }
    }
}

impl From<&char> for Position {
    fn from(item: &char) -> Self {
        match item {
            'r' => Position::Red,
            'o' => Position::Orange,
            'y' => Position::Yellow,
            'g' => Position::Green,
            'b' => Position::Blue,
            'v' => Position::Violet,
            _ => panic!("Invalid position: {}", item),
        }
    }
}

fn calc_distance(positions: Vec<Position>) -> i32 {
    let mut current_pos = Position::Red;
    let mut total_distance = 0;
    for next_pos in positions {
        total_distance += current_pos.distance(&next_pos);
        current_pos = next_pos;
    }
    total_distance
}

pub(crate) fn solution1(is_test: bool) -> usize {
    let input = parse_file_from_day(2, is_test).pop().unwrap();

    let positions: Vec<Position> = input
        .chars()
        .into_iter()
        .map(|c| Position::from(&c))
        .collect();

    calc_distance(positions) as usize
}

pub(crate) fn solution2(is_test: bool) -> usize {
    let input = parse_file_from_day(2, is_test).pop().unwrap();
    let mut positions: Vec<Position> = input
        .chars()
        .into_iter()
        .map(|c| Position::from(&c))
        .collect();
    positions.sort_by_key(|p| {
        Reverse(match p {
            Position::Red => 6,
            _ => *p as usize,
        })
    });

    calc_distance(positions) as usize
}
