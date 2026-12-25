use std::collections::HashMap;

use tree_sitter::Node;

use crate::{
    analysis::Entry,
    cognitive, cyclomatic, lines,
    metric::{Metric, Scores},
    nesting, parameters,
    rules::Rules,
    step::{Steps, total},
    tree::{children, text},
};

/// Measures the outermost functions; lambdas inside them count toward their owner.
pub fn functions(root: Node, source: &str, rules: &dyn Rules) -> Vec<Entry> {
    let mut collector = Collector {
        source,
        rules,
        scopes: Vec::new(),
        found: Vec::new(),
    };
    collector.visit(root);
    number_duplicates(&mut collector.found);
    collector.found
}

struct Collector<'a> {
    source: &'a str,
    rules: &'a dyn Rules,
    /// Names of the classes and variables around the current node
    scopes: Vec<&'a str>,
    found: Vec<Entry>,
}

impl Collector<'_> {
    fn visit(&mut self, node: Node) {
        if let Some(name) = self.rules.unit_name(node, self.source) {
            return self.measure(node, name);
        }
        let scope = self.rules.scope_name(node, self.source);
        self.scopes.extend(scope);
        for (_, child) in children(node) {
            self.visit(child);
        }
        if scope.is_some() {
            self.scopes.pop();
        }
    }

    fn measure(&mut self, node: Node, name: &str) {
        let steps = self.steps(node, name);
        self.found.push(Entry {
            name: [&self.scopes[..], &[name]].concat().join("."),
            line: node.start_position().row + 1,
            scores: self.scores(node, &steps),
            steps,
        });
    }

    fn steps(&self, node: Node, name: &str) -> Steps {
        let (source, rules) = (self.source, self.rules);
        Steps::from([
            (
                Metric::Cognitive,
                cognitive::measure(node, name, source, rules),
            ),
            (Metric::Cyclomatic, cyclomatic::measure(node, source, rules)),
            (Metric::Nesting, nesting::deepest(node, source, rules)),
        ])
    }

    fn scores(&self, node: Node, steps: &Steps) -> Scores {
        let explained = steps.iter().map(|(&metric, steps)| (metric, total(steps)));
        let counted = [
            (
                Metric::FunctionLines,
                lines::of_code(text(node, self.source)),
            ),
            (Metric::Parameters, parameters::count(node)),
        ];
        explained.chain(counted).collect()
    }
}

/// Makes repeated names unique: `x`, `x#2`, `x#3`.
fn number_duplicates(entries: &mut [Entry]) {
    let mut seen = HashMap::new();
    for entry in entries {
        let count = seen.entry(entry.name.clone()).or_insert(0);
        *count += 1;
        if *count > 1 {
            entry.name = format!("{}#{count}", entry.name);
        }
    }
}
