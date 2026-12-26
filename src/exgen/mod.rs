mod c;

use std::fmt::Display;

use crate::{dfa, rules::Rule};

pub fn example(name: &str) -> Option<Box<dyn ExampleGenerator>> {
    Some(if name.eq_ignore_ascii_case("c") {
        Box::new(c::CExample)
    } else {
        return Option::None;
    })
}

pub fn display<'a>(
    eg: &'a dyn ExampleGenerator,
    m: &'a dfa::MooreMachine,
    rules: &'a [Rule<'a>],
) -> DisplayMachine<'a> {
    DisplayMachine { eg, m, rules }
}

pub struct DisplayMachine<'a> {
    eg: &'a dyn ExampleGenerator,
    m: &'a dfa::MooreMachine,
    rules: &'a [Rule<'a>],
}

pub trait ExampleGenerator {
    fn write(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        machine: &dfa::MooreMachine,
        rules: &[Rule<'_>],
    ) -> std::fmt::Result;
}

impl<'a> Display for DisplayMachine<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.eg.write(f, self.m, self.rules)
    }
}
