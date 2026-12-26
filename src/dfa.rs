use std::fmt::Display;

#[derive(Debug, Clone)]
pub struct MooreMachine {
    pub states: Vec<State>,
    pub initial: usize,
}

#[derive(Debug, Clone)]
pub struct State {
    pub edges: Vec<Edge>,
    pub label: Option<usize>,
    pub default: Option<DefaultEdge>,
}

#[derive(Debug, Clone)]
pub struct Edge {
    pub to: usize,
    pub when: usize,
}

#[derive(Debug, Clone)]
pub struct DefaultEdge {
    pub to: usize,
}

impl MooreMachine {
    pub fn repr(&self) -> MooreMachineAsTxt<'_> {
        MooreMachineAsTxt { m: self }
    }
}

pub struct MooreMachineAsTxt<'a> {
    m: &'a MooreMachine,
}

impl<'a> Display for MooreMachineAsTxt<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "INITIAL: {}", self.m.initial)?;
        for (i, nod) in self.m.states.iter().enumerate() {
            writeln!(f, "STATE {i}:")?;
            if let Some(lbl) = &nod.label {
                writeln!(f, "\tLABEL {lbl}")?;
            }
            for edge in nod.edges.iter() {
                writeln!(
                    f,
                    "\tEDGE '{}' -> {}",
                    char::from_u32(edge.when as u32).unwrap(),
                    edge.to
                )?;
            }
            if let Some(def) = &nod.default {
                writeln!(f, "\tDEFAULT GOTO {}", def.to)?;
            } else {
                writeln!(f, "\tDEFAULT ABORT")?;
            }
        }

        Ok(())
    }
}
