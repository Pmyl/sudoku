use std::num::NonZero;

use crate::exact_cover_matrix_str::STR_REPR;

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct SudokuRuleSetKey {
    pub row: u8,
    pub col: u8,
    pub value: NonZero<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SudokuRuleSet {
    pub key: SudokuRuleSetKey,
    pub rules: Vec<bool>, // 81+81+81+81 rules
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleSet {
    pub key: usize,
    pub rules: Vec<bool>, // 81+81+81+81 rules
}

pub fn exact_cover_matrix() -> Vec<SudokuRuleSet> {
    STR_REPR
        .lines()
        .map(|line| {
            // Line starts with, for example, r9c1#6
            let mut bytes = line.bytes();
            bytes.next().unwrap(); // character 'r'
            let r = bytes.next().unwrap() - b'0';
            bytes.next().unwrap(); // character 'c'
            let c = bytes.next().unwrap() - b'0';
            bytes.next().unwrap(); // character '#'
            let v = bytes.next().unwrap() - b'0';

            bytes.next().unwrap(); // character ' '

            return SudokuRuleSet {
                key: SudokuRuleSetKey {
                    row: r,
                    col: c,
                    value: NonZero::new(v).unwrap(),
                },
                rules: bytes
                    .filter(|x| x != &b'|')
                    .map(|b| b != b' ')
                    .collect::<Vec<_>>(),
            };
        })
        .collect::<Vec<_>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_set_729() {
        assert_eq!(exact_cover_matrix().len(), 729)
    }

    #[test]
    fn rule_set_rules_324() {
        for rule_set in exact_cover_matrix() {
            assert_eq!(
                rule_set.rules.len(),
                324,
                "rule set :col {} row {} value {}",
                rule_set.key.col,
                rule_set.key.row,
                rule_set.key.value
            )
        }
    }

    #[test]
    fn first_rule_set_rules() {
        let exact_cover_matrix = exact_cover_matrix();
        let first = &exact_cover_matrix[0];
        assert_eq!(first.rules[81 * 0], true);
        assert_eq!(first.rules[81 * 0 + 1], false);
        assert_eq!(first.rules[81 * 1], true);
        assert_eq!(first.rules[81 * 1 + 1], false);
        assert_eq!(first.rules[81 * 2], true);
        assert_eq!(first.rules[81 * 2 + 1], false);
        assert_eq!(first.rules[81 * 3], true);
        assert_eq!(first.rules[81 * 3 + 1], false);

        let tenth = &exact_cover_matrix[9];
        assert_eq!(tenth.rules[1], true);
        assert_eq!(tenth.rules[2], false);
        assert_eq!(tenth.rules[81], true);
        assert_eq!(tenth.rules[82], false);
        assert_eq!(tenth.rules[81 * 2 + 9], true);
        assert_eq!(tenth.rules[81 * 2 + 10], false);
        assert_eq!(tenth.rules[81 * 3], true);
        assert_eq!(tenth.rules[81 * 3 + 1], false);
    }
}
