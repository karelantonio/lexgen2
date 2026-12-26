use std::{
    collections::{BTreeMap, BTreeSet, HashMap, VecDeque},
    fmt::Display,
};

use crate::dfa;

#[derive(Debug, Clone)]
pub struct AlmostMealyMachine {
    pub states: Vec<State>,
    pub initial: usize,
}

impl AlmostMealyMachine {
    pub fn new() -> Self {
        Self {
            states: vec![State::default()],
            initial: 0,
        }
    }

    pub fn repr(&self) -> AlmostMealyMachineAsTxt<'_> {
        AlmostMealyMachineAsTxt { m: self }
    }

    pub fn append(&mut self, other: &Self) -> usize {
        let off = self.states.len();
        self.states
            .extend(other.states.iter().map(|s| s.offset(off)));
        off
    }

    pub fn or(mut self, other: &Self) -> Self {
        let id = self.append(other);
        self.state_mut(self.initial).edges.push(Edge::epsilon(id));
        self
    }

    pub fn add_rule(mut self, other: &Self, emit: usize) -> Self {
        let off = self.append(other);
        self.state_mut(self.initial)
            .edges
            .push(Edge::epsilon(off + other.initial));
        for st in &mut self.states[off..] {
            if !st.isfinal {
                continue;
            }
            st.isfinal = false;

            st.edges.push(Edge::epsilon(self.initial));
            assert!(st.defaultedge.is_none());
            st.defaultedge = Some(DefaultEdge {
                output: vec![emit],
                to: self.initial,
                epsilon: false,
            });
        }
        self
    }

    pub fn seq(mut self, other: &Self) -> Self {
        let id = self.states.len();
        for st in self.states.iter_mut() {
            if !st.isfinal {
                continue;
            }
            st.isfinal = false;
            st.edges.push(Edge::epsilon(id));
        }
        let nid = self.append(other);
        assert_eq!(id, nid);
        self
    }

    pub fn any(mut self) -> Self {
        for (i, st) in self.states.iter_mut().enumerate() {
            if !st.isfinal || i == self.initial {
                continue;
            }
            st.edges.push(Edge::epsilon(self.initial));
        }
        self.state_mut(self.initial).isfinal = true;
        self
    }

    pub fn nonfinal(mut self) -> Self {
        for st in self.states.iter_mut() {
            st.isfinal = false
        }
        self
    }

    pub fn new_state(&mut self) -> usize {
        let ln = self.states.len();
        self.states.push(State::default());
        ln
    }

    pub fn state(&self, id: usize) -> &State {
        &self.states[id]
    }

    pub fn state_mut(&mut self, id: usize) -> &mut State {
        &mut self.states[id]
    }

    pub fn to_dfa(&self) -> dfa::MealyMachine {
        ToDfa {
            ndfa: self,
            cache: Default::default(),
            states: vec![],
        }
        .transform()
    }
}

#[derive(Default, Debug, Clone)]
pub struct State {
    pub isfinal: bool,
    pub edges: Vec<Edge>,
    pub defaultedge: Option<DefaultEdge>,
}

impl State {
    pub fn offset(&self, off: usize) -> Self {
        Self {
            isfinal: self.isfinal,
            edges: self.edges.iter().map(|e| e.offset(off)).collect(),
            defaultedge: self.defaultedge.as_ref().map(|e| e.offset(off)),
        }
    }
}

#[derive(Default, Debug, Clone)]
pub struct Edge {
    pub output: Vec<usize>,
    pub to: usize,
    pub when: usize,
    pub epsilon: bool,
}

impl Edge {
    pub fn offset(&self, off: usize) -> Self {
        Self {
            output: Vec::new(),
            to: self.to + off,
            when: self.when,
            epsilon: self.epsilon,
        }
    }

    pub fn epsilon(to: usize) -> Self {
        Self {
            output: Vec::new(),
            to,
            when: 0,
            epsilon: true,
        }
    }

    pub fn simple_edge(to: usize, c: usize) -> Self {
        Self {
            to,
            output: Vec::new(),
            when: c,
            epsilon: false,
        }
    }
}

#[derive(Default, Debug, Clone)]
pub struct DefaultEdge {
    pub output: Vec<usize>,
    pub to: usize,
    pub epsilon: bool,
}

impl DefaultEdge {
    pub fn offset(&self, off: usize) -> Self {
        Self {
            output: self.output.clone(),
            to: self.to + off,
            epsilon: self.epsilon,
        }
    }

    pub fn simple(to: usize) -> Self {
        Self {
            output: Vec::new(),
            to,
            epsilon: false,
        }
    }
}

struct ToDfa<'a> {
    ndfa: &'a AlmostMealyMachine,
    cache: HashMap<BTreeSet<usize>, usize>,
    states: Vec<dfa::State>,
}

enum SetToState {
    Exists(usize),
    New(usize),
}

impl<'a> ToDfa<'a> {
    pub fn transform(mut self) -> dfa::MealyMachine {
        let id = self.build_recursive(BTreeSet::from([self.ndfa.initial]));

        // remove dupd outputs on edges and sort them
        for st in self.states.iter_mut() {
            for edge in st.edges.iter_mut() {
                edge.actions.sort_unstable();
                edge.actions.dedup();
            }
            if let Some(def) = &mut st.default {
                def.actions.sort_unstable();
                def.actions.dedup();
            }
        }

        dfa::MealyMachine {
            states: self.states,
            initial: id,
        }
    }

    fn build_recursive(&mut self, mut nods: BTreeSet<usize>) -> usize {
        let id = match self.set_to_state(&mut nods) {
            SetToState::Exists(id) => return id,
            SetToState::New(id) => id,
        };

        // Collect all edge labels
        let mut labels: BTreeSet<usize> = BTreeSet::new();
        for node in nods.iter().copied() {
            let st = self.ndfa.state(node);
            for edge in st.edges.iter() {
                if edge.epsilon {
                    continue;
                }
                labels.insert(edge.when);
            }
        }

        // For each edge label see where that takes us
        for lbl in labels.into_iter() {
            let mut nextnodes = BTreeSet::new();
            let mut actions = Vec::new();
            for node in nods.iter().copied() {
                let mut found = false;
                let st = self.ndfa.state(node);
                for edge in st.edges.iter() {
                    if edge.epsilon || edge.when != lbl {
                        continue;
                    }
                    nextnodes.insert(edge.to);
                    actions.extend(&edge.output);
                    found = true;
                }

                if found {
                    continue;
                }

                if let Some(def) = &st.defaultedge
                    && !def.epsilon
                {
                    nextnodes.insert(def.to);
                    actions.extend(&def.output);
                }
            }
            let toid = self.build_recursive(nextnodes);
            self.state_mut(id).edges.push(dfa::Edge {
                to: toid,
                when: lbl,
                actions,
            });
        }

        // Now the default edges
        let mut tos = BTreeSet::new();
        let mut outps = Vec::new();

        for nod in nods.iter().copied() {
            let st = self.ndfa.state(nod);

            let Some(edge) = &st.defaultedge else {
                continue;
            };

            if edge.epsilon {
                continue;
            }

            tos.insert(edge.to);
            outps.extend(edge.output.iter().copied());
        }

        if tos.len() == 0 {
            return id;
        }

        let toid = self.build_recursive(tos);

        // Add the default edge
        self.state_mut(id).default = Some(dfa::DefaultEdge {
            to: toid,
            actions: outps,
        });

        id
    }

    fn state_mut(&mut self, id: usize) -> &mut dfa::State {
        &mut self.states[id]
    }

    fn set_to_state(&mut self, mut nods: &mut BTreeSet<usize>) -> SetToState {
        self.expand_epsilon(nods);
        if let Some(id) = self.cache.get(&nods) {
            return SetToState::Exists(*id);
        }

        // Create a new state
        let id = self.alloc_state();

        let mut edges = vec![];
        let mut defs = vec![];

        for node in nods.iter().copied() {
            // collect normal edges (excluding epsilon ones)
            for edge in self.ndfa.state(node).edges.iter() {
                if edge.epsilon {
                    continue;
                }
                edges.push(edge.clone());
            }
            // collect default edges
            if let Some(def) = &self.ndfa.state(node).defaultedge
                && !def.epsilon
            {
                defs.push(def.clone());
            }
        }

        self.cache.insert(nods.clone(), id);

        SetToState::New(id)
    }

    fn alloc_state(&mut self) -> usize {
        let id = self.states.len();
        self.states.push(dfa::State {
            edges: Vec::new(),
            default: Option::None,
        });
        id
    }

    fn expand_epsilon(&self, nods: &mut BTreeSet<usize>) {
        let mut q: VecDeque<usize> = nods.iter().copied().collect();
        while let Some(nod) = q.pop_front() {
            // Visit edges and collect thos
            let st = self.ndfa.state(nod);

            // default edge
            if let Some(def) = &st.defaultedge
                && def.epsilon
            {
                if nods.insert(def.to) {
                    q.push_back(def.to);
                }
            }

            // other edges
            for to in self.ndfa.state(nod).edges.iter() {
                if !to.epsilon {
                    continue;
                }

                if nods.insert(to.to) {
                    q.push_back(to.to);
                }
            }
        }
    }
}

pub struct AlmostMealyMachineAsTxt<'a> {
    m: &'a AlmostMealyMachine,
}

impl<'a> Display for AlmostMealyMachineAsTxt<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "INITIAL: {}", self.m.initial)?;
        for (i, nod) in self.m.states.iter().enumerate() {
            writeln!(f, "STATE {i}:")?;
            for edge in nod.edges.iter() {
                if edge.epsilon {
                    writeln!(f, "\tEDGE EPSILON -> {}", edge.to)?;
                } else {
                    writeln!(
                        f,
                        "\tEDGE '{}' -> {}",
                        char::from_u32(edge.when as u32).unwrap(),
                        edge.to
                    )?;
                    for out in &edge.output {
                        writeln!(f, "\t\tACTION {}", out)?;
                    }
                }
            }

            if let Some(def) = &nod.defaultedge {
                if def.epsilon {
                    writeln!(f, "\tDEFAULT EPSILON GOTO {}", def.to)?;
                } else {
                    writeln!(f, "\tDEFAULT GOTO {}", def.to)?;
                    for out in &def.output {
                        writeln!(f, "\t\tACTION {}", out)?;
                    }
                }
            } else {
                writeln!(f, "\tDEFAULT ABORT")?;
            }
        }

        Ok(())
    }
}
