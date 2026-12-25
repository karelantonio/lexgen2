use std::fmt::Display;

#[derive(Debug, Clone)]
pub struct MealyMachine {
    pub states: Vec<State>,
    pub initial: usize,
}

#[derive(Debug, Clone)]
pub struct State {
    pub edges: Vec<Edge>,
    pub default: Option<DefaultEdge>,
}

#[derive(Debug, Clone)]
pub struct Edge {
    pub to: usize,
    pub when: usize,
    pub actions: Vec<usize>,
}

#[derive(Debug, Clone)]
pub struct DefaultEdge {
    pub to: usize,
    pub actions: Vec<usize>,
}

impl MealyMachine {
    pub fn repr(&self) -> MealyMachineAsTxt<'_> {
        MealyMachineAsTxt { m: self }
    }
}

pub struct MealyMachineAsTxt<'a> {
    m: &'a MealyMachine,
}

impl<'a> Display for MealyMachineAsTxt<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "INITIAL: {}", self.m.initial)?;
        for (i, nod) in self.m.states.iter().enumerate() {
            writeln!(f, "STATE {i}:")?;
            for edge in nod.edges.iter() {
                writeln!(
                    f,
                    "\tEDGE '{}' -> {}",
                    char::from_u32(edge.when as u32).unwrap(),
                    edge.to
                )?;

                for outp in edge.actions.iter() {
                    writeln!(f, "\t\tACTION {outp}")?;
                }
            }
            if let Some(def) = &nod.default {
                writeln!(f, "\tDEFAULT GOTO {}", def.to)?;
                for outp in def.actions.iter() {
                    writeln!(f, "\t\tACTION {outp}")?;
                }
            } else {
                writeln!(f, "\tDEFAULT ABORT")?;
            }
        }

        Ok(())
    }
}
