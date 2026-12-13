//! PROBLEM
//!
//! A common security method used for online banking is to ask the user for three random characters
//! from a passcode. For example, if the passcode was 531278, they may ask for the 2nd, 3rd, and
//! 5th characters; the expected reply would be: 317.
//!
//! The text file, keylog.txt, contains fifty successful login attempts.
//!
//! Given that the three characters are always asked for in order, analyse the file so as to
//! determine the shortest possible secret passcode of unknown length.
//!
//! ANSWER: 73162890

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use crate::util::problem_data_path;

fn visit(
    node: char,
    graph: &BTreeMap<char, BTreeSet<char>>,
    visited: &mut BTreeSet<char>,
    result: &mut Vec<char>,
) {
    if !visited.insert(node) {
        return;
    }
    if let Some(neighbors) = graph.get(&node) {
        for &next_node in neighbors {
            visit(next_node, graph, visited, result);
        }
    }
    result.push(node);
}

pub fn solve(file_path: &Path) -> String {
    let contents = fs::read_to_string(file_path).expect("failed to read keylog data file");
    let mut graph: BTreeMap<char, BTreeSet<char>> = BTreeMap::new();

    for line in contents.lines().map(str::trim) {
        let chars: Vec<char> = line.chars().collect();
        if chars.len() != 3 {
            continue;
        }
        graph.entry(chars[0]).or_default().insert(chars[1]);
        graph.entry(chars[1]).or_default().insert(chars[2]);
        graph.entry(chars[2]).or_default();
    }

    let mut result = Vec::with_capacity(graph.len());
    let mut visited = BTreeSet::new();
    for &node in graph.keys() {
        visit(node, &graph, &mut visited, &mut result);
    }
    result.reverse();
    result.into_iter().collect()
}

pub fn solve_default() -> String {
    let path = problem_data_path("p079_keylog.txt");
    solve(&path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("73162890", solve_default());
    }
}
