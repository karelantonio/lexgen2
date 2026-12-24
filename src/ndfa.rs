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

    pub fn append(&mut self, other: &Self) -> usize {
        let off = self.states.len();
        self.states
            .extend(other.states.iter().map(|s| s.offset(off)));
        off
    }

    pub fn or(mut self, other: &Self) -> Self {
        let id = self.append(other);
        self.state_mut(self.initial)
            .edges
            .push(Edge::epsilon(id, 0));
        self
    }

    pub fn seq(mut self, other: &Self) -> Self {
        let id = self.append(other);
        for st in self.states.iter_mut() {
            if !st.isfinal {
                continue;
            }
            st.isfinal = false;
            st.edges.push(Edge::epsilon(id, 0));
        }
        self
    }

    pub fn any(mut self) -> Self {
        for (i, st) in self.states.iter_mut().enumerate() {
            if !st.isfinal || i == self.initial {
                continue;
            }
            st.edges.push(Edge::epsilon(self.initial, 0));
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
        ln + 1
    }

    pub fn state(&self, id: usize) -> &State {
        &self.states[id]
    }

    pub fn state_mut(&mut self, id: usize) -> &mut State {
        &mut self.states[id]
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
    pub output: usize,
    pub to: usize,
    pub when: usize,
    pub epsilon: bool,
}

impl Edge {
    pub fn offset(&self, off: usize) -> Self {
        Self {
            output: self.output + off,
            to: self.to + off,
            when: self.when,
            epsilon: self.epsilon,
        }
    }

    pub fn epsilon(to: usize, output: usize) -> Self {
        Self {
            output,
            to,
            when: 0,
            epsilon: true,
        }
    }

    pub fn simple_edge(to: usize, c: char) -> Self {
        Self {
            to,
            output: 0,
            when: c as usize,
            epsilon: true,
        }
    }
}

#[derive(Default, Debug, Clone)]
pub struct DefaultEdge {
    pub output: usize,
    pub to: usize,
    pub epsilon: bool,
}

impl DefaultEdge {
    pub fn offset(&self, off: usize) -> Self {
        Self {
            output: self.output + off,
            to: self.to + off,
            epsilon: self.epsilon,
        }
    }

    pub fn simple(to: usize, outp: usize) -> Self {
        Self {
            output: outp,
            to,
            epsilon: false,
        }
    }
}
