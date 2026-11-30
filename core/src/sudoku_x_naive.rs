use std::num::NonZero;

use crate::{
    exact_cover_matrix::{RuleSet, SudokuRuleSet, exact_cover_matrix},
    sudoku::Sudoku,
};

// Exact cover explanation: https://en.wikipedia.org/wiki/Exact_cover
// Exact cover matrix for Sudoku: https://www.stolaf.edu/people/hansonr/sudoku/exactcovermatrix.htm
// Per ogni cella iniziale (original_cells), dobbiamo togliere dalla exact cover matrix
// tutte le righe di constraint // dei numeri diversi dal numero nella cella.
// Per esempio: se r1c7 ha il numero inizial 5, va tenuta solo la riga
// r1c7#5 e vanno rimosse r1c7#1, r1c7#2, r1c7#3, r1c7#4, r1c7#6, r1c7#7, r1c7#8, r1c7#9
//
// SudokuXNaive usa https://en.wikipedia.org/wiki/Knuth%27s_Algorithm_X
// senza Dancing Links

pub struct SudokuXNaive {
    matrix: Vec<SudokuRuleSet>,
}

impl SudokuXNaive {
    pub fn new(cells: [Option<NonZero<u8>>; 81]) -> SudokuXNaive {
        let mut matrix = exact_cover_matrix();

        for (i, cell) in cells
            .into_iter()
            .enumerate()
            .filter_map(|(i, c)| c.map(|c| (i, c)))
        {
            let row = (i / 9) as u8 + 1;
            let col = (i % 9) as u8 + 1;

            // Remove rules that match r and c but not v
            matrix.retain(|rule_set| {
                rule_set.key.row != row || rule_set.key.col != col || rule_set.key.value == cell
            });
        }

        SudokuXNaive { matrix }
    }
}

impl Sudoku for SudokuXNaive {
    fn reset(&mut self) {
        todo!()
    }

    fn index(&self) -> Option<usize> {
        todo!()
    }

    fn clues_count(&self) -> usize {
        todo!()
    }

    fn is_complete_and_valid(&self) -> bool {
        todo!()
    }

    fn cell(&self, _x: usize, _y: usize) -> &Option<NonZero<u8>> {
        &None
    }

    fn step_count(&self) -> usize {
        todo!()
    }

    fn is_valid(&self) -> bool {
        todo!()
    }

    fn backtracking_count(&self) -> usize {
        todo!()
    }

    fn invalid_attempts(&self) -> usize {
        todo!()
    }

    fn visited_cells_heatmap(&self) -> &[usize; 81] {
        todo!()
    }

    fn invalid_attempts_heatmap(&self) -> &[usize; 81] {
        todo!()
    }

    fn backtracked_heatmap(&self) -> &[usize; 81] {
        todo!()
    }

    fn solve(&mut self) -> Option<()> {
        todo!()
    }

    fn next(&mut self) -> Option<bool> {
        todo!()
    }
}

fn solve<S>(matrix: &Vec<RuleSet<S>>) -> Option<Vec<&S>> {
    if matrix.len() == 0 {
        return Some(vec![]);
    }

    let columns_count = matrix[0].rules.len();

    for col_i in 0..columns_count {
        let mut has_one = false;
        for rule_set in matrix {
            let row = &rule_set.rules;
            if row[col_i] == true {
                has_one = true;
                break;
            }
        }

        if has_one == false {
            return None;
        }
    }

    Some(matrix.iter().map(|f| &f.key).collect())
}

#[cfg(test)]
mod tests {
    use data::ToNonZero;

    use super::*;

    #[test]
    fn remove_existing_rule_set() {
        #[rustfmt::skip]
        let data: [u8; 81] = [
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 1, 0, 2, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        let sudoku = SudokuXNaive::new(data.to_non_zero());

        let results = sudoku
            .matrix
            .iter()
            .filter(|f| (f.key.col == 3 && f.key.row == 3) || (f.key.col == 5 && f.key.row == 3))
            .collect::<Vec<_>>();

        assert_eq!(results.len(), 2)
    }

    #[test]
    fn check_length_matrix_removing_2_cells() {
        #[rustfmt::skip]
        let data: [u8; 81] = [
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 1, 0, 2, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        let sudoku = SudokuXNaive::new(data.to_non_zero());

        let results = sudoku.matrix.iter().len();

        assert_eq!(results, 729 - 16)
    }

    #[test]

    fn no_columns() {
        let data = vec![];
        let result = solve::<()>(&data);

        assert!(result.unwrap().is_empty());
    }

    #[test]
    fn no_rules() {
        let data = vec![
            RuleSet {
                key: 1,
                rules: vec![false, false, false, false],
            },
            RuleSet {
                key: 2,
                rules: vec![true, true, true, false],
            },
        ];
        let result = solve(&data);

        assert_eq!(result, None);
    }

    #[test]
    fn solution_one_row() {
        let data = vec![RuleSet {
            key: 1,
            rules: vec![true, true, true, true],
        }];
        let result = solve(&data);

        assert_eq!(result, Some(vec![&1]));
    }

    #[test]
    fn two_rows_exact_cover() {
        let data = vec![
            RuleSet {
                key: 1,
                rules: vec![true, false, true, false],
            },
            RuleSet {
                key: 2,
                rules: vec![false, true, false, true],
            },
        ];
        let result = solve(&data);

        assert_eq!(result, Some(vec![&1, &2]));
    }

    #[test]
    fn three_rows_two_exact_cover() {
        let data = vec![
            RuleSet {
                key: 1,
                rules: vec![true, false, true, false],
            },
            RuleSet {
                key: 2,
                rules: vec![true, true, true, false],
            },
            RuleSet {
                key: 3,
                rules: vec![false, true, false, true],
            },
        ];
        let result = solve(&data);

        assert_eq!(result, Some(vec![&1, &3]));
    }
}
