use std::io::{Write, stdout};

use crate::sudoku_dlx::{Node, down, right};

pub fn print_nodes(root: *mut Node) {
    unsafe {
        print!("<-[R.]->");
        stdout().flush();
        let mut current = right(root);

        let mut i = 1;
        loop {
            print!("<-[H{}]->", i);
            stdout().flush();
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
            print!("        ");
            stdout().flush();

            let mut current_header = right(root);

            let mut is_there_any_after_row = false;

            loop {
                let mut current_node = down(current_header);
                loop {
                    if current_node == current_header {
                        print!("        ");
                        stdout().flush();
                        break;
                    }

                    let current_row = (*current_node).row;
                    if row == current_row {
                        print!("<-[N{}]->", row);
                        stdout().flush();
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
