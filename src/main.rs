mod dfa;
mod exgen;
mod expr;
mod ndfa;
mod opt;
mod rules;

use std::{
    fmt::{Debug, Display},
    fs::read_to_string,
    io,
};

use getopt::{Item, Parser, argh, opth, optvh};

fn main() -> Result<(), ErrMsg> {
    let cmd = Parser::new([
        opth('h', "Print this help message"),
        opth('n', "Print the intermediate ndfa"),
        optvh(
            'e',
            "LANG",
            "Write to stdout a small example in the given language (Possible languages: C)",
        ),
        optvh(
            's',
            "TEST",
            "Simulate the final automata against the given string",
        ),
        optvh(
            'p',
            "PASSES",
            "Number (non-negative) of optimization passes to reduce equivalent states, default 1",
        ),
        opth('t', "Print the final dfa as readable text"),
        argh("file", "File containing the rules"),
    ]);

    let mut fname = Option::None;
    let mut print_ndfa = false;
    let mut sim = Option::None;
    let mut exlang = Option::None;
    let mut passes = 1usize;
    let mut repr = MachineReprFormat::AdjList;

    for opt in cmd.parse() {
        match opt {
            Item::Opt('h', _) => {
                println!("{}", cmd.usage());
                return Ok(());
            }
            Item::Opt('n', _) => {
                print_ndfa = true;
            }
            Item::Opt('s', sample) => sim = Option::Some(sample),
            Item::Opt('e', ex) => {
                let Some(ex) = exgen::example(&ex) else {
                    return Err(warn_usage(&cmd, format!("unknown language: {ex}")));
                };
                exlang = Some(ex);
            }
            Item::Opt('p', num) => {
                passes = num
                    .parse::<usize>()
                    .map_err(|_| warn_usage(&cmd, "invalid argument provided to -p".into()))?;
            }
            Item::Opt('t', _) => {
                repr = MachineReprFormat::Text;
            }
            Item::Arg(arg) if fname.is_none() => fname = Option::Some(arg),
            Item::Arg(arg) => {
                return Err(warn_usage(&cmd, format!("unexpected argument: {}", arg)));
            }

            Item::Unknown(c) => {
                return Err(warn_usage(&cmd, format!("unknown option: -{c}")));
            }
            Item::MissingOptArg(c) => {
                return Err(warn_usage(
                    &cmd,
                    format!("option -{c} requires an argument"),
                ));
            }
            _ => unreachable!(),
        }
    }

    let Some(fname) = fname else {
        return Err(warn_usage(&cmd, format!("no file specified")));
    };

    // Open the file
    let txt = read_to_string(fname)?;

    // Parse the rules
    let rules = rules::parse_rules(&txt);

    // Build the automata
    let mut machine = ndfa::AlmostMooreMachine::new();
    for (i, rule) in rules.iter().enumerate() {
        let ex = expr::parse_expr(rule.rule).map_err(|e| ErrMsg {
            msg: format!("{e}: {}", rule.rule),
        })?;
        machine = machine.add_rule(&ex.to_ndfa(), i + 1);
    }

    if print_ndfa {
        eprintln!("Non deterministic automata:\n{}", machine.repr());
    }

    // Convert to DFA
    let machine = machine.to_dfa();

    // warn if machine accepts empty string
    if machine.states[machine.initial].label.is_some() {
        eprintln!("WARNING: Machine accepts empty string, programs WILL hang on invalid input");
    }

    // Optimize
    let machine = opt::reduce_eqv(&machine, passes);

    //
    if let Some(ex) = exlang {
        println!("{}", exgen::display(ex.as_ref(), &machine, &rules));
        return Ok(());
    }

    // Print the machine
    let displ: &dyn Display = match repr {
        MachineReprFormat::Text => &machine.repr(),
        MachineReprFormat::AdjList => &machine.adjlist(),
    };

    println!("{displ}");

    if let Some(sim) = sim {
        simulate(&machine, &sim);
    }

    // Ok(())
    Ok(())
}

fn simulate(machine: &dfa::MooreMachine, txt: &str) {
    let mut id = machine.initial;
    let mut chrs = txt.chars();
    'mainloop: loop {
        // lookup that edge
        let c = chrs.next().map(|c| c as usize).unwrap_or(0);

        if let Some(lbl) = &machine.states[id].label {
            println!("MARK {lbl}");
        }

        let st = &machine.states[id];
        for edge in st.edges.iter() {
            if edge.when != c as usize {
                continue;
            }

            println!("ACCEPT '{}'", char::from_u32(c as u32).unwrap());
            println!("GOTO {}", edge.to);
            id = edge.to;

            continue 'mainloop;
        }

        let Some(def) = &st.default else {
            println!("STOP (no output edge found)");
            break;
        };

        println!("ACCEPT '{}'", char::from_u32(c as u32).unwrap());
        println!("GOTO {}", def.to);
        id = def.to;
    }
}

enum MachineReprFormat {
    Text,
    AdjList,
}

fn warn_usage(cmd: &Parser, msg: String) -> ErrMsg {
    ErrMsg {
        msg: cmd.warn_usage(&msg).to_string(),
    }
}

struct ErrMsg {
    msg: String,
}

impl Display for ErrMsg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

impl Debug for ErrMsg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl From<io::Error> for ErrMsg {
    fn from(value: io::Error) -> Self {
        Self {
            msg: value.to_string(),
        }
    }
}

impl std::error::Error for ErrMsg {}
