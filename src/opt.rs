use crate::dfa::{DefaultEdge, Edge, MooreMachine, State};

pub fn reduce_eqv(m: &MooreMachine, passes: usize) -> MooreMachine {
    let mut name = vec![0; m.states.len()];
    for i in 0..m.states.len() {
        name[i] = i;
    }
    let mut tmp1 = Vec::<(usize, usize)>::with_capacity(m.states.len());
    let mut tmp2 = Vec::<(usize, usize)>::with_capacity(m.states.len());

    for _ in 0..passes {
        for i in 0..m.states.len() {
            if name[i] != i {
                // it was removed
                continue;
            }

            for j in i + 1..m.states.len() {
                if name[j] != j {
                    // it was removed
                    continue;
                }

                // check if are equivalent
                if equiv_states(i, j, m, &name, &mut tmp1, &mut tmp2) {
                    // merge them
                    name[j] = i;
                }
            }
        }
    }

    let oldname = name
        .iter()
        .copied()
        .enumerate()
        .filter_map(|(i, j)| if i == j { Some(i) } else { None })
        .collect::<Vec<usize>>();

    let mut newname = Vec::<usize>::from(name.as_slice());

    for (new, old) in oldname.iter().copied().enumerate() {
        newname[old] = new;
    }

    let states = oldname
        .into_iter()
        .map(|oldid| migrate_state(oldid, m, &name, &newname, &mut tmp1))
        .collect();

    MooreMachine {
        states,
        initial: newname[name[m.initial]],
    }
}

fn migrate_state(
    oldid: usize,
    m: &MooreMachine,
    name: &[usize],
    newname: &[usize],
    tmp: &mut Vec<(usize, usize)>,
) -> State {
    tmp.clear();
    let oldst = &m.states[oldid];

    tmp.extend(oldst.edges.iter().map(|e| (e.when, newname[name[e.to]])));
    tmp.sort_unstable();
    tmp.dedup();

    State {
        label: oldst.label,
        edges: tmp
            .iter()
            .copied()
            .map(|(when, to)| Edge { when, to })
            .collect(),
        default: oldst.default.as_ref().map(|e| DefaultEdge {
            to: newname[name[e.to]],
        }),
    }
}

fn equiv_states(
    i: usize,
    j: usize,
    m: &MooreMachine,
    name: &[usize],
    tmp1: &mut Vec<(usize, usize)>,
    tmp2: &mut Vec<(usize, usize)>,
) -> bool {
    tmp1.clear();
    tmp2.clear();

    let sti = &m.states[i];
    let stj = &m.states[j];

    if sti.label != stj.label {
        return false;
    }

    if sti.default.as_ref().map(|e| name[e.to]) != sti.default.as_ref().map(|e| name[e.to]) {
        return false;
    }

    tmp1.extend(sti.edges.iter().map(|e| (e.when, name[e.to])));
    tmp2.extend(stj.edges.iter().map(|e| (e.when, name[e.to])));

    tmp1.sort_unstable();
    tmp2.sort_unstable();

    tmp1.dedup();
    tmp2.dedup();

    tmp1 == tmp2
}
