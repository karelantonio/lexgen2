use std::range::Range;

use crate::ndfa::{self, AlmostMealyMachine};

pub enum Atom {
    // A single character
    Char(char),
    // A class of characters:
    // [a-zA-Z_]
    // [^a-zA-Z]
    Class(ClassEx),
    // A group of atoms:
    // (link?)
    Group(Vec<Atom>),
    // Optional
    // (maybe)?
    Maybe(Box<Atom>),
    // The star
    // 0*
    Any(Box<Atom>),
    // The plus:
    // 1+
    OneOrMore(Box<Atom>),
    // A choice:
    // A|B
    Choice(Box<Atom>, Box<Atom>),
}

pub struct ClassEx {
    singles: Vec<char>,
    ranges: Vec<Range<char>>,
    excluded: bool,
}

impl Atom {
    pub fn to_ndfa(&self) -> ndfa::AlmostMealyMachine {
        match self {
            Atom::Char(c) => {
                let mut m = AlmostMealyMachine::new();
                let acc = m.new_state();
                m.state_mut(acc).isfinal = true;
                m.state_mut(m.initial)
                    .edges
                    .push(ndfa::Edge::simple_edge(acc, *c));
                m
            }
            Atom::Class(class_ex) => {
                let mut m = ndfa::AlmostMealyMachine::new();
                let acc = m.new_state();
                m.state_mut(acc).isfinal = true;

                if class_ex.excluded {
                    // [^abc]
                    let rej = m.new_state();
                    m.state_mut(m.initial).edges = class_ex.simple_edges(rej);
                    m.state_mut(m.initial).defaultedge = Some(ndfa::DefaultEdge::simple(acc, 0));
                } else {
                    // [a-b]
                    m.state_mut(m.initial).edges = class_ex.simple_edges(acc);
                }
                m
            }
            Atom::Group(atoms) => {
                let mut m = AlmostMealyMachine::new();
                for atom in atoms.iter() {
                    m = m.seq(&atom.to_ndfa());
                }
                m
            }
            Atom::Maybe(atom) => {
                let mut m = atom.to_ndfa();
                m.state_mut(m.initial).isfinal = true;
                m
            }
            Atom::Any(atom) => atom.to_ndfa().any(),
            Atom::OneOrMore(atom) => {
                let m = atom.to_ndfa();
                let m2 = m.clone().any();
                m.seq(&m2)
            }
            Atom::Choice(atom, atom1) => atom.to_ndfa().or(&atom1.to_ndfa()),
        }
    }
}

impl ClassEx {
    pub fn simple_edges(&self, to: usize) -> Vec<ndfa::Edge> {
        let mut bld = vec![];

        for &chr in self.singles.iter() {
            bld.push(ndfa::Edge::simple_edge(to, chr));
        }

        for &rg in self.ranges.iter() {
            for chr in rg {
                bld.push(ndfa::Edge::simple_edge(to, chr));
            }
        }

        bld
    }
}
