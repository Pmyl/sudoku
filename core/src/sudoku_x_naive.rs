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
    stack: IterStack,
    steps: usize,
    clues_count: usize,
    cells: [Option<NonZero<u8>>; 81],
    original_cells: [Option<NonZero<u8>>; 81],
}

impl SudokuXNaive {
    pub fn new(cells: [Option<NonZero<u8>>; 81]) -> SudokuXNaive {
        let mut matrix = exact_cover_matrix();
        let mut clues_count = 0;

        for (i, cell) in cells
            .into_iter()
            .enumerate()
            .filter_map(|(i, c)| c.map(|c| (i, c)))
        {
            clues_count += 1;

            let row = (i / 9) as u8 + 1;
            let col = (i % 9) as u8 + 1;

            // Remove rules that match r and c but not v
            matrix.retain(|rule_set| {
                rule_set.key.row != row || rule_set.key.col != col || rule_set.key.value == cell
            });
        }

        let mut sudoku = SudokuXNaive {
            original_cells: cells.clone(),
            cells,
            matrix,
            stack: vec![],
            solution: None,
            steps: 0,
            clues_count,
        };
        sudoku.reset();
        sudoku
    }

    fn do_step(&mut self, amount: usize) -> Option<bool> {
        self.steps += amount;
        let iter_result = solve_iter(&mut self.stack, amount);
        match iter_result {
            IterResult::Complete(solution) => {
                self.solution =
                    solution.map(|v| v.into_iter().map(|i| self.matrix[i].key.clone()).collect());

                if let Some(solution) = &self.solution {
                    for key in solution {
                        self.cells[(key.col - 1) as usize + (key.row - 1) as usize * 9] =
                            Some(NonZero::new(key.value.get()).unwrap());
                    }
                    Some(true)
                } else {
                    Some(false)
                }
            }
            IterResult::Incomplete => {
                self.cells = self.original_cells.clone();
                if let Some((_, _, partial_solution)) = self.stack.last() {
                    for key in partial_solution.iter().map(|i| &self.matrix[*i].key) {
                        self.cells[(key.col - 1) as usize + (key.row - 1) as usize * 9] =
                            Some(NonZero::new(key.value.get()).unwrap());
                    }
                }
                None
            }
        }
    }
}

impl Sudoku for SudokuXNaive {
    fn reset(&mut self) {
        let rule_set_matrix: Vec<RuleSet> = self
            .matrix
            .iter()
            .enumerate()
            .map(|(i, r)| RuleSet {
                key: i,
                rules: r.rules.clone(),
            })
            .collect();

        self.stack = vec![(
            rule_set_matrix.clone(),
            rule_set_matrix[0].rules.len(),
            BTreeSet::new(),
        )];
        self.steps = 0;
        self.solution = None;
        self.cells = self.original_cells.clone();
    }

    fn index(&self) -> Option<usize> {
        None
    }

    fn clues_count(&self) -> usize {
        self.clues_count
    }

    fn is_complete_and_valid(&self) -> bool {
        self.solution.is_some()
    }

    fn cell(&self, x: usize, y: usize) -> &Option<NonZero<u8>> {
        &self.cells[x + y * 9]
    }

    fn step_count(&self) -> usize {
        self.steps
    }

    fn is_valid(&self) -> bool {
        self.solution.is_some()
    }

    fn backtracking_count(&self) -> usize {
        0
    }

    fn invalid_attempts(&self) -> usize {
        0
    }

    fn visited_cells_heatmap(&self) -> &[usize; 81] {
        &[0; 81]
    }

    fn invalid_attempts_heatmap(&self) -> &[usize; 81] {
        &[0; 81]
    }

    fn backtracked_heatmap(&self) -> &[usize; 81] {
        &[0; 81]
    }

    fn solve(&mut self) -> Option<()> {
        loop {
            match self.do_step(1000000000) {
                Some(true) => return Some(()),
                Some(false) => return None,
                None => (),
            };
        }
        // let rule_set_matrix: Vec<RuleSet> = self
        //     .matrix
        //     .iter()
        //     .enumerate()
        //     .map(|(i, r)| RuleSet {
        //         key: i,
        //         rules: r.rules.clone(),
        //     })
        //     .collect();
        // let solution = solve_with_recursion(&rule_set_matrix);
        // self.solution =
        //     solution.map(|v| v.into_iter().map(|i| self.matrix[i].key.clone()).collect());

        // if self.solution.is_none() {
        //     None
        // } else {
        //     Some(())
        // }
    }

    fn next(&mut self) -> Option<bool> {
        self.do_step(1)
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
    true_columns_in_row: HashSet<usize>, // columns to remove
    row_with_ones: HashSet<usize>,       // rows to remove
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

fn solve_with_recursion(matrix: &Vec<RuleSet>) -> Option<Vec<usize>> {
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

enum IterResult {
    Complete(Option<BTreeSet<usize>>),
    Incomplete,
}

type IterStack = Vec<(Vec<RuleSet>, usize, BTreeSet<usize>)>;

fn solve_iter(stack: &mut IterStack, mut steps: usize) -> IterResult {
    while let Some((matrix, columns_count, partial_solution)) = stack.pop() {
        if steps == 0 {
            return IterResult::Incomplete;
        }
        steps -= 1;

        if columns_count == 0 {
            return IterResult::Complete(Some(partial_solution));
        }

        let ordered_columns = order_columns_with_the_least_ones(&matrix);

        if ordered_columns[0].1 == 0 {
            continue;
        }

        let mut extra_stack = vec![];
        let mut useless_rows = HashSet::new();

        for (col_i, _) in ordered_columns {
            let rows_with_one = choose_rows_with_one(&matrix, col_i);
            for row_i in &rows_with_one {
                let mut new_partial_solution = partial_solution.clone();
                new_partial_solution.insert(matrix[*row_i].key);

                let true_columns_in_row = matrix[*row_i]
                    .rules
                    .iter()
                    .enumerate()
                    .filter(|(_, x)| **x == true)
                    .map(|s| s.0)
                    .collect::<HashSet<_>>();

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

                row_with_ones.extend(&useless_rows);

                let new_columns_count = columns_count - true_columns_in_row.len();
                let new_matrix = clear_matrix(&matrix, true_columns_in_row, row_with_ones);

                extra_stack.push((new_matrix, new_columns_count, new_partial_solution));
            }

            useless_rows.extend(rows_with_one);
        }

        stack.extend(extra_stack.into_iter().rev().collect::<Vec<_>>());
    }

    IterResult::Complete(None)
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
    let mut useless_rows = HashSet::new();

    for (col_i, _) in ordered_columns {
        let rows_with_one = choose_rows_with_one(matrix, col_i);
        for row_i in &rows_with_one {
            let mut new_partial_solution = partial_solution.clone();
            new_partial_solution.insert(matrix[*row_i].key);

            let true_columns_in_row = matrix[*row_i]
                .rules
                .iter()
                .enumerate()
                .filter(|(_, x)| **x == true)
                .map(|s| s.0)
                .collect::<HashSet<_>>();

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

            row_with_ones.extend(&useless_rows);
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
        useless_rows.extend(rows_with_one);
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
        let result = solve_with_recursion(&data);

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
        let result = solve_with_recursion(&data);

        assert_eq!(result, None);
    }

    #[test]
    fn solution_one_row() {
        let data = vec![RuleSet {
            key: 1,
            rules: vec![true, true, true, true],
        }];
        let result = solve_with_recursion(&data);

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
        let result = solve_with_recursion(&data);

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
        let result = solve_with_recursion(&data).map(|mut x| {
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
        let result = solve_with_recursion(&data).map(|mut x| {
            x.sort();
            x
        });

        assert_eq!(result, Some(vec![2, 4, 6]));
    }

    #[test]
    fn try_one_sudoku() {
        let mut exact_cover = SudokuXNaive::new(data::norwig2()[7]); // data::SUDOKU_EXAMPLE_1.to_non_zero()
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
