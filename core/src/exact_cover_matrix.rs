use std::num::NonZero;

use crate::exact_cover_matrix_str::STR_REPR;

#[derive(Clone)]
pub struct SudokuRuleSetKey {
    pub row: u8,
    pub col: u8,
    pub value: NonZero<u8>,
}

pub type SudokuRuleSet = RuleSet<SudokuRuleSetKey>;

#[derive(Debug, PartialEq, Eq)]
pub struct RuleSet<S> {
    pub key: S,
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
}
