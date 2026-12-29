use std::{num::NonZero, ptr};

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
// SudokuX usa https://en.wikipedia.org/wiki/Dancing_links
// rispetto a SudokuXNaive

pub struct SudokuDlx {
    full_matrix: Vec<SudokuRuleSet>,
    nodes_bag: Nodes,
    solution: Option<Vec<SudokuRuleSetKey>>,
    cells: [Option<NonZero<u8>>; 81],
}

#[derive(Default, Debug)]
pub struct Node {
    pub is_root: bool,
    pub header: Option<HeaderData>,
    pub left: *mut Node,
    pub right: *mut Node,
    pub up: *mut Node,
    pub down: *mut Node,
    pub row: usize,
}

#[derive(Debug)]
pub struct HeaderData {
    pub column: usize,
    // ones_count: usize,
}

// This only holds all the nodes to ensure that they don't get deallocated
// Everything will work through pointers
struct Nodes {
    bag: Vec<Node>,
}

impl Nodes {
    pub fn new(capacity: usize) -> Self {
        Self {
            bag: Vec::with_capacity(capacity),
        }
    }

    pub fn push(&mut self, node: Node) -> *mut Node {
        let last = self.bag.push_within_capacity(node).unwrap();
        last.left = last;
        last.right = last;
        last.up = last;
        last.down = last;
        last
    }

    pub fn root(&mut self) -> *mut Node {
        &mut self.bag[0]
    }
}

fn doubled_linked_list(matrix: &Vec<RuleSet>) -> Nodes {
    // this is to build the vec with a specified allocation to avoid reallocation.
    let mut node_count = 0;
    // root
    node_count += 1;
    // headers (i.e. one per column)
    node_count += matrix[0].rules.len();
    // all the ones
    node_count += matrix
        .iter()
        .flat_map(|r| r.rules.iter().filter(|rule| **rule).collect::<Vec<_>>())
        .count();

    let mut nodes_bag = Nodes::new(node_count);

    let root = nodes_bag.push(Node {
        is_root: true,
        ..Default::default()
    });

    let mut last = root;

    // create all headers
    for column in 0..matrix[0].rules.len() {
        let header = nodes_bag.push(Node {
            header: Some(HeaderData { column }),
            ..Default::default()
        });

        link_right(last, header);
        last = header;
    }

    // create all rules connection
    for row in matrix {
        let mut last_left_rule: *mut Node = ptr::null_mut();
        for (col_i, rule) in row.rules.iter().enumerate() {
            if *rule {
                let node = nodes_bag.push(Node {
                    row: row.key,
                    ..Default::default()
                });

                if !last_left_rule.is_null() {
                    link_right(last_left_rule, node);
                }

                last_left_rule = node;

                let top = up(right_times(root, col_i + 1));
                link_down(top, node);
            }
        }
    }

    nodes_bag
}

impl SudokuDlx {
    pub fn new(cells: [Option<NonZero<u8>>; 81]) -> SudokuDlx {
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

        let mut dlx = SudokuDlx {
            full_matrix: matrix,
            nodes_bag: Nodes::new(0),
            cells,
            solution: None,
        };

        dlx.reset();
        dlx
    }
}

impl Sudoku for SudokuDlx {
    fn reset(&mut self) {
        let rule_set_matrix: Vec<RuleSet> = self
            .full_matrix
            .iter()
            .enumerate()
            .map(|(i, r)| RuleSet {
                key: i,
                rules: r.rules.clone(),
            })
            .collect();

        self.nodes_bag = doubled_linked_list(&rule_set_matrix);
    }

    fn index(&self) -> Option<usize> {
        None
    }

    fn clues_count(&self) -> usize {
        0
    }

    fn is_complete_and_valid(&self) -> bool {
        self.solution.is_some()
    }

    fn cell(&self, x: usize, y: usize) -> &Option<NonZero<u8>> {
        &self.cells[x + y * 9]
    }

    fn step_count(&self) -> usize {
        0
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
        match solve(self.nodes_bag.root()) {
            Some(v) => {
                self.solution = Some(
                    v.into_iter()
                        .map(|i| self.full_matrix[i].key.clone())
                        .collect(),
                );

                for key in self.solution.as_ref().unwrap() {
                    self.cells[(key.col - 1) as usize + (key.row - 1) as usize * 9] =
                        Some(NonZero::new(key.value.get()).unwrap());
                }

                Some(())
            }
            None => None,
        }
    }

    fn next(&mut self) -> Option<bool> {
        todo!()
    }
}

fn column_with_less_ones(root: *mut Node) -> *mut Node {
    let mut column = right(root);
    let mut column_with_less_values = column;
    let mut count = usize::MAX;

    while column != root {
        let mut current_count = 0;
        let initial_node = down(column);
        let mut node = initial_node;
        while node != column {
            current_count += 1;
            node = down(node);
        }

        if current_count < count {
            count = current_count;
            column_with_less_values = column;
        }

        column = right(column);
    }
    // println!("== FOUND LEAST NODES {}", count);
    column_with_less_values
}

fn solve(root: *mut Node) -> Option<Vec<usize>> {
    if right(root) == root {
        return Some(vec![]);
    }

    let chosen_column = column_with_less_ones(root);
    // println!("Chosen column {:?}", unsafe { &(*chosen_column).header });
    let mut first_node_of_row = down(chosen_column);
    while !is_header(first_node_of_row) {
        let chosen_row = first_node_of_row.row();
        // println!("Chosen row {}", chosen_row);
        let mut node = first_node_of_row;

        let mut headers: Vec<*mut Node> = vec![];
        loop {
            headers.push(header_of(node));
            node = right(node);
            if first_node_of_row == node {
                break;
            }
        }

        let mut removed_nodes = vec![];
        // loop all columns with 1 in the chosen row
        for header in headers {
            // loop all rows
            let mut first_node = down(header);

            while !is_header(first_node) {
                // loop all cells of the row
                let mut node = right(first_node);
                while node != first_node {
                    removed_nodes.push(remove_node(node));
                    node = right(first_node);
                }

                first_node = down(first_node);
            }

            removed_nodes.push(remove_node(header));
        }

        // println!(">> Deep solve");
        if let Some(mut partial_solution) = solve(root) {
            // println!("!! Found solution");
            partial_solution.push(chosen_row);
            return Some(partial_solution);
        }

        // println!("<< Back track");

        for removed_node in removed_nodes.into_iter().rev() {
            restore_node(removed_node);
        }

        first_node_of_row = down(first_node_of_row);
    }

    None
}

fn remove_ones(row_node: *mut Node) -> Vec<*mut Node> {
    let mut headers: Vec<*mut Node> = vec![];
    let mut node = row_node;
    loop {
        headers.push(header_of(node));
        node = right(node);
        if row_node == node {
            break;
        }
    }

    let mut removed_nodes = vec![];
    // loop all columns with 1 in the chosen row
    for header in headers {
        // loop all rows
        let mut first_node = down(header);

        while !is_header(first_node) {
            // loop all cells of the row
            let mut node = right(first_node);
            while node != first_node {
                removed_nodes.push(remove_node(node));
                node = right(first_node);
            }

            first_node = down(first_node);
        }

        removed_nodes.push(remove_node(header));
    }

    removed_nodes
}

trait WithRow {
    fn row(self) -> usize;
}

impl WithRow for *mut Node {
    fn row(self) -> usize {
        unsafe { (*self).row }
    }
}

fn is_header(node: *mut Node) -> bool {
    unsafe { (*node).header.is_some() }
}

pub fn header_of(node: *mut Node) -> *mut Node {
    unsafe {
        if (*node).header.is_some() {
            node
        } else {
            header_of(up(node))
        }
    }
}

fn link_right(existing: *mut Node, new_right: *mut Node) {
    unsafe {
        (*new_right).right = (*existing).right;
        (*(*existing).right).left = new_right;

        (*existing).right = new_right;
        (*new_right).left = existing;
    }
}

fn link_left(existing: *mut Node, new_left: *mut Node) {
    unsafe {
        (*new_left).left = (*existing).left;
        (*(*existing).left).right = new_left;

        (*existing).left = new_left;
        (*new_left).right = existing;
    }
}

// new_up
//   |
// existing
fn link_up(existing: *mut Node, new_up: *mut Node) {
    unsafe {
        let existing_up = (*existing).up;
        (*new_up).up = existing_up;
        (*existing_up).down = new_up;

        (*existing).up = new_up;
        (*new_up).down = existing;
    }
}

// existing
//   |
// new_down
fn link_down(existing: *mut Node, new_down: *mut Node) {
    unsafe {
        let existing_down = (*existing).down;
        (*new_down).down = existing_down;
        (*existing_down).up = new_down;

        (*existing).down = new_down;
        (*new_down).up = existing;
    }
}

pub fn left(node: *mut Node) -> *mut Node {
    unsafe { (*node).left }
}

pub fn right(node: *mut Node) -> *mut Node {
    unsafe { (*node).right }
}

fn right_times(node: *mut Node, times: usize) -> *mut Node {
    let mut last = node;
    for _ in 0..times {
        unsafe {
            last = (*last).right;
        }
    }

    last
}

fn down_times(node: *mut Node, times: usize) -> *mut Node {
    let mut last = node;
    for _ in 0..times {
        unsafe {
            last = (*last).down;
        }
    }

    last
}

pub fn down(node: *mut Node) -> *mut Node {
    unsafe { (*node).down }
}

pub fn up(node: *mut Node) -> *mut Node {
    unsafe { (*node).up }
}

fn remove_node(node: *mut Node) -> *mut Node {
    unsafe {
        (*(*node).left).right = (*node).right;
        (*(*node).right).left = (*node).left;
        (*(*node).up).down = (*node).down;
        (*(*node).down).up = (*node).up;
    }

    node
}

fn restore_node(node: *mut Node) {
    unsafe {
        (*(*node).left).right = node;
        (*(*node).right).left = node;
        (*(*node).up).down = node;
        (*(*node).down).up = node;
    }
}

#[cfg(test)]
mod test {
    use data::{SUDOKU_EXAMPLE_1, ToNonZero};

    use crate::dlx_printer::print_nodes;

    use super::*;

    #[test]
    fn test_creation() {
        let mut stuff = Nodes::new(2);
        let root = stuff.push(Node {
            is_root: true,
            ..Default::default()
        });
        let header1 = stuff.push(Node {
            header: Some(HeaderData { column: 0 }),
            ..Default::default()
        });

        link_right(root, header1);

        assert_eq!(left(root), header1);
        assert_eq!(right(root), header1);

        remove_node(header1);

        assert_eq!(left(root), root);
        assert_eq!(right(root), root);

        restore_node(header1);

        assert_eq!(left(root), header1);
        assert_eq!(right(root), header1);
    }

    #[test]
    fn test_link_up_down() {
        let mut stuff = Nodes::new(3);
        let h = stuff.push(Node {
            row: 9999,
            ..Default::default()
        });
        let n1 = stuff.push(Node {
            row: 1,
            ..Default::default()
        });
        let n2 = stuff.push(Node {
            row: 2,
            ..Default::default()
        });

        link_down(h, n1);
        link_down(n1, n2);

        unsafe {
            let one_down = down(h);
            let two_down = down(down(h));
            let three_down = down(down(down(h)));
            assert_eq!(
                one_down,
                n1,
                "error expected row {} but got row {}",
                (*n1).row,
                (*one_down).row,
            );
            assert_eq!(
                two_down,
                n2,
                "error expected row {} but got row {}",
                (*n1).row,
                (*two_down).row,
            );
            assert_eq!(
                three_down,
                h,
                "error expected row {} but got row {}",
                (*h).row,
                (*three_down).row,
            );
        }
    }

    #[test]
    fn test_columns_links() {
        let data = vec![
            RuleSet {
                key: 0,
                rules: vec![true, false, true, true, false, false, true],
            },
            RuleSet {
                key: 1,
                rules: vec![true, false, false, true, false, false, false],
            },
            RuleSet {
                key: 2,
                rules: vec![false, false, false, true, true, false, true],
            },
            RuleSet {
                key: 3,
                rules: vec![false, false, true, false, true, true, false],
            },
            RuleSet {
                key: 4,
                rules: vec![false, true, true, false, false, true, true],
            },
            RuleSet {
                key: 5,
                rules: vec![false, true, false, false, false, false, true],
            },
        ];

        let mut bag = doubled_linked_list(&data);

        let root = bag.root();

        let header1 = right(root);
        assert_eq!(unsafe { (*down(header1)).row }, 0);
        assert_eq!(unsafe { (*down(down(header1))).row }, 1);
        assert_eq!(down(down(down(header1))), header1);

        let s = down(right(right(root)));
        unsafe {
            assert_eq!((*s).row, 4);
        }

        println!("\n== ORIGINAL ==");
        print_nodes(root);

        println!("\n== REMOVED ONE ==");
        let removed = remove_node(right(down(right(root))));
        print_nodes(root);

        println!("\n== RESTORED ONE ==");
        restore_node(removed);
        print_nodes(root);

        println!("\n== REMOVE FIRST COLUMN FIRST ROW ==");
        let removed = remove_ones(down(right(root)));
        print_nodes(root);

        println!("\n== RESTORE FIRST COLUMN FIRST ROW ==");
        for rem in removed.into_iter().rev() {
            restore_node(rem);
        }
        print_nodes(root);

        let solution = solve(root);
        println!("{:?}", solution);
    }

    #[test]
    fn try_one_sudoku() {
        let mut dlx = SudokuDlx::new(data::SUDOKU_EXAMPLE_1.to_non_zero());
        let result = dlx.solve();
    }

    #[test]
    fn test_sudoku_dlx() {
        SudokuDlx::new(SUDOKU_EXAMPLE_1.to_non_zero()).solve();
    }
}
