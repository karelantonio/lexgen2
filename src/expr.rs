use std::{ops::RangeInclusive, str::Chars};

use crate::ndfa::{self, AlmostMooreMachine};

#[derive(Debug, Clone)]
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

#[derive(Debug, Clone)]
pub struct ClassEx {
    singles: Vec<char>,
    ranges: Vec<RangeInclusive<char>>,
    excluded: bool,
}

impl Atom {
    pub fn to_ndfa(&self) -> ndfa::AlmostMooreMachine {
        match self {
            Atom::Char(c) => {
                let mut m = AlmostMooreMachine::new();
                let acc = m.new_state();
                m.state_mut(acc).isfinal = true;
                m.state_mut(m.initial)
                    .edges
                    .push(ndfa::Edge::simple_edge(acc, *c as usize));
                m
            }
            Atom::Class(class_ex) => {
                let mut m = ndfa::AlmostMooreMachine::new();
                let acc = m.new_state();
                m.state_mut(acc).isfinal = true;

                if class_ex.excluded {
                    // [^abc]
                    let rej = m.new_state();
                    m.state_mut(m.initial).edges = class_ex.simple_edges(rej);
                    m.state_mut(m.initial).defaultedge = Some(ndfa::DefaultEdge::simple(acc));
                } else {
                    // [a-b]
                    m.state_mut(m.initial).edges = class_ex.simple_edges(acc);
                }
                m
            }
            Atom::Group(atoms) => {
                let mut m = AlmostMooreMachine::new();
                m.state_mut(m.initial).isfinal = true;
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
            bld.push(ndfa::Edge::simple_edge(to, chr as usize));
        }

        for rg in self.ranges.iter() {
            for chr in rg.clone() {
                bld.push(ndfa::Edge::simple_edge(to, chr as usize));
            }
        }

        bld
    }
}

pub fn parse_expr(s: &str) -> Result<Atom, &'static str> {
    let (sub, mut rem) = parse_atoms(s.chars())?;
    match rem.next() {
        Option::Some(_) => Err("trailing data after group"),
        Option::None => Ok(sub),
    }
}

fn parse_atoms(mut s: Chars) -> Result<(Atom, Chars), &'static str> {
    let mut atms = Vec::new();

    let mut prev = s.clone();
    while let Some(c) = s.next() {
        if c == '\\' {
            // Expect a scaped sequence

            let Some(chr) = s.next() else {
                return Err("Found empty escape sequence");
            };
            atms.push(Atom::Char(escaped(chr)));
        } else if c == '[' {
            // Start of a class

            let (sub, rem) = parse_class(s)?;
            s = rem;
            let Some(']') = s.next() else {
                return Err("Expected ]");
            };
            atms.push(sub);
        } else if c == '(' {
            // Start of a group

            let (sub, rem) = parse_atoms(s)?;
            s = rem;
            let Some(')') = s.next() else {
                return Err("Expected )");
            };
            atms.push(sub);
        } else if c == ']' {
            // End of a class (?)

            return Err("Unmatched end of group: ]");
        } else if c == '|' {
            // A choice group

            let Some(left) = atms.pop() else {
                return Err("choice (|) at the start of group");
            };

            let (sub, rem) = parse_atoms(s)?;
            let mut itr = match sub {
                Atom::Group(gr) => gr.into_iter(),
                other => vec![other].into_iter(),
            };

            let Some(right) = itr.next() else {
                return Err("choice (|) at the end of a group");
            };

            atms.push(Atom::Choice(left.into(), right.into()));
            atms.extend(&mut itr);

            s = rem;
            break;
        } else if c == ')' {
            // End of a group

            s = prev;
            break;
        } else if c == '?' {
            // Optional

            let Some(prev) = atms.pop() else {
                return Err("optional (?) at the start of group");
            };
            atms.push(Atom::Maybe(prev.into()));
        } else if c == '*' {
            // zero or more

            let Some(prev) = atms.pop() else {
                return Err("star (*) at the start of group");
            };
            atms.push(Atom::Any(prev.into()));
        } else if c == '+' {
            // one or more

            let Some(prev) = atms.pop() else {
                return Err("plus (+) at the start of a group");
            };
            atms.push(Atom::OneOrMore(prev.into()));
        } else {
            // Any other character

            atms.push(Atom::Char(c));
        }

        prev = s.clone();
    }

    Ok((Atom::Group(atms), s))
}

fn parse_class(mut s: Chars) -> Result<(Atom, Chars), &'static str> {
    let mut singles = Vec::new();
    let mut ranges = Vec::new();
    let mut excluded = false;

    s = {
        let cp = s.clone();
        if let Some('^') = s.next() {
            excluded = true;
            s
        } else {
            cp
        }
    };

    loop {
        let (ci, rem) = class_item(s)?;
        s = rem;

        match ci {
            ClassItem::Single(c) => singles.push(c),
            ClassItem::Range(l, r) => ranges.push(l..=r),
            ClassItem::Done => {
                break Ok((
                    Atom::Class(ClassEx {
                        singles,
                        ranges,
                        excluded,
                    }),
                    s,
                ));
            }
        }
    }
}

fn class_item(mut s: Chars) -> Result<(ClassItem, Chars), &'static str> {
    let copy = s.clone();

    match s.next() {
        Some(']') | Option::None => Ok((ClassItem::Done, copy)),
        Some(c) => {
            // Check if is escaped
            if c == '\\' {
                let Some(c) = s.next() else {
                    return Err("escape sequence at end of text");
                };
                return Ok((ClassItem::Single(escaped(c)), s));
            }

            let copy = s.clone();
            // TODO: Add support for escaped sequences
            if let Some('-') = s.next() {
                if let Some(nxt) = s.next() {
                    Ok((ClassItem::Range(c, nxt), s))
                } else {
                    return Err("expected character in range but found end");
                }
            } else {
                Ok((ClassItem::Single(c), copy))
            }
        }
    }
}

fn escaped(c: char) -> char {
    if c == '\n' {
        '\n'
    } else if c == '\r' {
        '\r'
    } else if c == '\t' {
        '\t'
    } else {
        c
    }
}

enum ClassItem {
    Single(char),
    Range(char, char),
    Done,
}
