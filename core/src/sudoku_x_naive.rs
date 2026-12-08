use std::{
    collections::{BTreeSet, HashSet},
    num::NonZero,
};

use crate::{
    exact_cover_matrix::{RuleSet, SudokuRuleSet, SudokuRuleSetKey, exact_cover_matrix},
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
    solution: Option<Vec<SudokuRuleSetKey>>,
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

        SudokuXNaive {
            matrix,
            solution: None,
        }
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
        let rule_set_matrix = self
            .matrix
            .iter()
            .enumerate()
            .map(|(i, r)| RuleSet {
                key: i,
                rules: r.rules.clone(),
            })
            .collect();
        let solution = solve(&rule_set_matrix);
        self.solution =
            solution.map(|v| v.into_iter().map(|i| self.matrix[i].key.clone()).collect());

        if self.solution.is_none() {
            None
        } else {
            Some(())
        }
    }

    fn next(&mut self) -> Option<bool> {
        todo!()
    }
}

fn order_columns_with_the_least_ones(matrix: &Vec<RuleSet>) -> Vec<(usize, usize)> {
    if matrix.is_empty() {
        return vec![(0, 0)];
    }

    let columns_count = matrix[0].rules.len();
    let mut results = Vec::with_capacity(columns_count);
    for col_i in 0..columns_count {
        let mut ones_count = 0;
        for rule_set in matrix {
            let row = &rule_set.rules;
            if row[col_i] == true {
                ones_count += 1;
            }
        }

        results.push((col_i, ones_count));
    }

    results.sort_by_key(|f| f.1);
    results
}

fn choose_rows_with_one(matrix: &Vec<RuleSet>, col_i: usize) -> Vec<usize> {
    matrix
        .iter()
        .enumerate()
        .filter(|(_, f)| f.rules[col_i] == true)
        .map(|f| f.0)
        .collect()
}

fn clear_matrix(
    matrix: &Vec<RuleSet>,
    true_columns_in_row: Vec<usize>,
    row_with_ones: HashSet<usize>,
) -> Vec<RuleSet> {
    let mut new_matrix = Vec::with_capacity(matrix.len() - row_with_ones.len());

    for (row_index, rule_set) in matrix.iter().enumerate() {
        if !row_with_ones.contains(&row_index) {
            let new_rule_set = rule_set
                .rules
                .iter()
                .enumerate()
                .filter(|(i, _)| !true_columns_in_row.contains(i))
                .map(|f| *f.1)
                .collect::<Vec<_>>();

            new_matrix.push(RuleSet {
                key: rule_set.key.clone(),
                rules: new_rule_set,
            });
        }
    }

    new_matrix
}

fn solve(matrix: &Vec<RuleSet>) -> Option<Vec<usize>> {
    if matrix.len() == 0 {
        return Some(vec![]);
    }

    solve_rec(
        matrix,
        matrix[0].rules.len(),
        BTreeSet::new(),
        &mut HashSet::new(),
    )
    .map(|s| s.into_iter().collect())
}

fn solve_rec(
    matrix: &Vec<RuleSet>,
    columns_count: usize,
    partial_solution: BTreeSet<usize>,
    non_winning_solutions: &mut HashSet<BTreeSet<usize>>,
) -> Option<BTreeSet<usize>> {
    if columns_count == 0 {
        return Some(partial_solution);
    }

    let ordered_columns = order_columns_with_the_least_ones(matrix);

    if ordered_columns[0].1 == 0 {
        return None;
    }

    for (col_i, _) in ordered_columns {
        for row_i in choose_rows_with_one(matrix, col_i) {
            let mut new_partial_solution = partial_solution.clone();
            new_partial_solution.insert(matrix[row_i].key);

            if non_winning_solutions.contains(&new_partial_solution) {
                // println!("non winning solution");
                continue;
            } else {
                non_winning_solutions.insert(new_partial_solution.clone());
            }

            let true_columns_in_row = matrix[row_i]
                .rules
                .iter()
                .enumerate()
                .filter(|(_, x)| **x == true)
                .map(|s| s.0)
                .collect::<Vec<_>>();

            let mut row_with_ones: HashSet<usize> = HashSet::new();
            for j in &true_columns_in_row {
                row_with_ones.extend(
                    &matrix
                        .iter()
                        .enumerate()
                        .filter(|(_, p)| p.rules[*j] == true)
                        .map(|f| f.0)
                        .collect::<HashSet<usize>>(),
                );
            }

            let new_columns_count = columns_count - true_columns_in_row.len();
            let new_matrix = clear_matrix(matrix, true_columns_in_row, row_with_ones);

            if let Some(re) = solve_rec(
                &new_matrix,
                new_columns_count,
                new_partial_solution,
                non_winning_solutions,
            ) {
                return Some(re);
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use data::ToNonZero;

    use crate::sudoku_array::SudokuArray;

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
        let result = solve(&data);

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

        assert_eq!(result, Some(vec![1]));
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

        assert_eq!(result, Some(vec![1, 2]));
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
        let result = solve(&data).map(|mut x| {
            x.sort();
            x
        });

        assert_eq!(result, Some(vec![1, 3]));
    }

    #[test]
    fn wikipedia_example() {
        let data = vec![
            RuleSet {
                key: 1,
                rules: vec![true, false, true, true, false, false, true],
            },
            RuleSet {
                key: 2,
                rules: vec![true, false, false, true, false, false, false],
            },
            RuleSet {
                key: 3,
                rules: vec![false, false, false, true, true, false, true],
            },
            RuleSet {
                key: 4,
                rules: vec![false, false, true, false, true, true, false],
            },
            RuleSet {
                key: 5,
                rules: vec![false, true, true, false, false, true, true],
            },
            RuleSet {
                key: 6,
                rules: vec![false, true, false, false, false, false, true],
            },
        ];
        let result = solve(&data).map(|mut x| {
            x.sort();
            x
        });

        assert_eq!(result, Some(vec![2, 4, 6]));
    }

    #[test]
    fn try_one_sudoku() {
        let mut exact_cover = SudokuXNaive::new(data::norwig2()[7]); // data::SUDOKU_EXAMPLE_1
        let result = exact_cover.solve();
        assert_eq!(result, Some(()));
        let mut cells = [0; 81];

        for key in exact_cover.solution.as_ref().unwrap() {
            cells[(key.col - 1) as usize + (key.row - 1) as usize * 9] = key.value.get()
        }

        for row in cells.chunks_exact(9) {
            println!("{:?}", row)
        }

        assert!(SudokuArray::new(cells.to_non_zero()).is_valid());
        assert_eq!(exact_cover.solution.as_ref().unwrap().len(), 81);
    }
}
