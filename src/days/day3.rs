use crate::common::day::Day;
use std::error::Error;
pub struct Day3;
impl Day for Day3 {
    fn get_name(&self) -> &str {
        "Foggy Forest"
    }

    fn get_file_key(&self) -> &str {
        "day3"
    }

    fn get_description(&self) -> &str {
        "Matching trees"
    }

    fn solve_part1(&self, input: &str) -> Result<String, Box<dyn Error>> {
        let forest = Forest::new(input);
        let mut square = Square::new();
        let mut matches = 0;
        while square.size <= forest.width {
            let mut matches_for_size = 0;
            let res = loop {
                match forest.match_square(&square) {
                    SquareMatchResult::PassedWidth => square.lfcr(),
                    SquareMatchResult::PassedHeight => break matches_for_size,
                    SquareMatchResult::NoMatch => square.move_one(),
                    SquareMatchResult::Match => {
                        matches_for_size += 1;
                        square.move_one();
                    }
                }
            };
            matches += res;
            square.reset_and_grow();
        }
        Ok(matches.to_string())
    }

    fn solve_part2(&self, input: &str) -> Result<String, Box<dyn Error>> {
        let forest = Forest::new(input);
        let mut square = Square::new();
        let mut matches = 0;
        while square.size <= forest.width {
            let mut matches_for_size = 0;
            let res = loop {
                match forest.match_square(&square) {
                    SquareMatchResult::PassedWidth => square.lfcr(),
                    SquareMatchResult::PassedHeight => break matches_for_size,
                    SquareMatchResult::NoMatch => {
                        if !square.rotate() {
                            square.reset_rotation();
                            square.move_one();
                        }
                    }
                    SquareMatchResult::Match => {
                        matches_for_size += 1;
                        if !square.rotate() {
                            square.reset_rotation();
                            square.move_one();
                        }
                    }
                }
            };
            matches += res;
            square.reset_and_grow();
        }
        Ok(matches.to_string())
    }
}

#[derive(Debug)]
struct Forest {
    trees: Vec<Vec<bool>>,
    width: usize,
    height: usize,
}

impl Forest {
    fn new(input: &str) -> Self {
        let mut trees = Vec::new();
        for line in input.trim().lines() {
            let mut line_vec = Vec::new();
            for c in line.trim().chars() {
                match c {
                    '#' => line_vec.push(true),
                    '.' => line_vec.push(false),
                    c => panic!("Unexpected item: {}", c),
                }
            }
            trees.push(line_vec);
        }
        let width = trees[0].len();
        let height = trees.len();
        Forest {
            trees,
            width,
            height,
        }
    }

    fn match_square(&self, square: &Square) -> SquareMatchResult {
        if square.passes_height(self.height) {
            SquareMatchResult::PassedHeight
        } else if square.passes_width(self.width) {
            SquareMatchResult::PassedWidth
        } else if self.match_square_unchecked(square) {
            SquareMatchResult::Match
        } else {
            SquareMatchResult::NoMatch
        }
    }
    fn match_square_unchecked(&self, square: &Square) -> bool {
        self.trees[square.left_top().0][square.left_top().1]
            && self.trees[square.right_top().0][square.right_top().1]
            && self.trees[square.left_bottom().0][square.left_bottom().1]
            && self.trees[square.right_bottom().0][square.right_bottom().1]
    }
}

enum SquareMatchResult {
    PassedWidth,
    PassedHeight,
    NoMatch,
    Match,
}

#[derive(Debug)]
struct Square {
    // 0 = row , 1 = place in row
    lt: (usize, usize),
    rt: (usize, usize),
    lb: (usize, usize),
    rb: (usize, usize),
    size: usize,
    rotations: usize,
}

impl Square {
    fn new() -> Self {
        Square {
            lt: (0, 0),
            rt: (0, 1),
            lb: (1, 0),
            rb: (1, 1),
            size: 1,
            rotations: 0,
        }
    }
    fn lfcr(&mut self) {
        self.rotations = 0;
        self.lt = (self.lt.0 + 1, 0);
        self.rt = (self.rt.0 + 1, self.size);
        self.lb = (self.lb.0 + 1, 0);
        self.rb = (self.rb.0 + 1, self.size);
    }
    fn reset_and_grow(&mut self) {
        self.size += 1;
        self.rotations = 0;
        self.lt = (0, 0);
        self.rt = (0, self.size);
        self.lb = (self.size, 0);
        self.rb = (self.size, self.size);
    }
    fn move_one(&mut self) {
        self.lt.1 += 1;
        self.rt.1 += 1;
        self.lb.1 += 1;
        self.rb.1 += 1;
    }
    fn reset_rotation(&mut self) {
        self.lt.1 -= self.rotations;
        self.rt.0 -= self.rotations;
        self.lb.0 += self.rotations;
        self.rb.1 += self.rotations;
        self.rotations = 0;
    }
    fn rotate(&mut self) -> bool {
        if self.rotations >= self.size - 1 {
            return false;
        }
        self.lt.1 += 1;
        self.rt.0 += 1;
        self.lb.0 -= 1;
        self.rb.1 -= 1;
        self.rotations += 1;
        true
    }

    fn left_top(&self) -> (usize, usize) {
        self.lt
    }
    fn right_top(&self) -> (usize, usize) {
        self.rt
    }
    fn left_bottom(&self) -> (usize, usize) {
        self.lb
    }
    fn right_bottom(&self) -> (usize, usize) {
        self.rb
    }

    fn passes_width(&self, width: usize) -> bool {
        self.rt.1 >= width
    }

    fn passes_height(&self, height: usize) -> bool {
        self.rb.0 >= height
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1_1() {
        let day = Day3;
        let input = "#...#
        .....
        .....
        .....
        #...#";
        let res = day.solve_part1(input).unwrap();
        assert_eq!(res, "1");
    }
    #[test]
    fn example_1_2() {
        let day = Day3;
        let input = ".#..#
        .....
        .....
        .#..#
        .....";
        let res = day.solve_part1(input).unwrap();
        assert_eq!(res, "1");
    }
    #[test]
    fn example_1_3() {
        let day = Day3;
        let input = ".....
        .....
        .##..
        .##..
        .....";
        let res = day.solve_part1(input).unwrap();
        assert_eq!(res, "1");
    }
    #[test]
    fn example_1_4() {
        let day = Day3;
        let input = "#.###
        .##.#
        ##.##
        .#.#.
        .##.#";
        let res = day.solve_part1(input).unwrap();
        assert_eq!(res, "1");
    }
    #[test]
    fn example_1_5() {
        let day = Day3;
        let input = "#..#
        .##.
        .##.
        #..#";
        let res = day.solve_part1(input).unwrap();
        assert_eq!(res, "2");
    }
    #[test]
    fn example_1_6() {
        let day = Day3;
        let input = "#.#.#
        .....
        #.#.#
        .....
        #.#.#";
        let res = day.solve_part1(input).unwrap();
        assert_eq!(res, "5");
    }
    #[test]
    fn example_1_7() {
        let day = Day3;
        let input = "#####
        #####
        #####
        #####
        #####";
        let res = day.solve_part1(input).unwrap();
        assert_eq!(res, "30");
    }
    #[test]
    fn example_2_1() {
        let day = Day3;
        let input = "#...#
        .....
        .....
        .....
        #...#";
        let res = day.solve_part2(input).unwrap();
        assert_eq!(res, "1");
    }
    #[test]
    fn example_2_2() {
        let day = Day3;
        let input = "
        .#...
        ....#
        .....
        #....
        ...#.";
        let res = day.solve_part2(input).unwrap();
        assert_eq!(res, "1");
    }
    #[test]
    fn example_2_3() {
        let day = Day3;
        let input = "..#..
        .....
        #...#
        .....
        ..#..";
        let res = day.solve_part2(input).unwrap();
        assert_eq!(res, "1");
    }
    #[test]
    fn example_2_4() {
        let day = Day3;
        let input = "....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....";
        let res = day.solve_part2(input).unwrap();
        assert_eq!(res, "1");
    }
    #[test]
    fn example_2_5() {
        let day = Day3;
        let input = "#..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#";
        let res = day.solve_part2(input).unwrap();
        assert_eq!(res, "6");
    }
    #[test]
    fn example_2_6() {
        let day = Day3;
        let input = "..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#..#";
        let res = day.solve_part2(input).unwrap();
        assert_eq!(res, "6");
    }
    #[test]
    fn example_2_7() {
        let day = Day3;
        let input = "#.###
        .##.#
        ##.##
        .#.#.
        .##.#";
        let res = day.solve_part2(input).unwrap();
        assert_eq!(res, "5");
    }
    #[test]
    fn example_2_8() {
        let day = Day3;
        let input = "#######
        #######
        #######
        #######
        #######
        #######
        #######";
        let res = day.solve_part2(input).unwrap();
        assert_eq!(res, "196");
    }
}
