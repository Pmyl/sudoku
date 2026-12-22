use std::io::{Write, stdout};

use crate::sudoku_dlx::{Node, down, left, right, up};

pub fn print_nodes(root: *mut Node) {
    unsafe {
        print!("<-[R.]->");
        stdout().flush().unwrap();
        let mut current = right(root);

        let mut i = 1;
        loop {
            print!("<-[H{}]->", i);
            stdout().flush().unwrap();
            i += 1;

            current = right(current);
            if current == root {
                break;
            }
        }
        println!();

        let mut row = 0;
        loop {
            // root size
            print!("  [{}]   ", row);
            stdout().flush().unwrap();

            let mut current_header = right(root);

            let mut is_there_any_after_row = false;

            loop {
                let mut current_node = down(current_header);
                loop {
                    if current_node == current_header {
                        print!("        ");
                        stdout().flush().unwrap();
                        break;
                    }

                    let current_row = (*current_node).row;
                    if row == current_row {
                        print!(
                            "<{}[N.]{}>",
                            find_header_index(left(current_node)),
                            find_header_index(right(current_node))
                        );
                        stdout().flush().unwrap();
                        // maybe there is any after row, this is to have simpler code even though it may be slower
                        is_there_any_after_row = true;
                        break;
                    } else if row < current_row {
                        is_there_any_after_row = true;
                    }
                    current_node = down(current_node);
                }

                current_header = right(current_header);
                if current_header == root {
                    break;
                }
            }

            row += 1;
            println!();

            if !is_there_any_after_row {
                break;
            }
        }
    }
}

fn find_header_index(node: *mut Node) -> usize {
    unsafe {
        let mut current = node;
        loop {
            if (*current).header.is_some() {
                break;
            }
            current = up(current);
        }

        let mut index = 0;
        loop {
            if (*current).is_root {
                break;
            }

            index += 1;
            current = left(current);
        }

        index
    }
}
