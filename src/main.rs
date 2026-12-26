mod dfa;
mod expr;
mod ndfa;
mod rules;

use std::{
    fmt::{Debug, Display},
    fs::read_to_string,
    io,
};

use getopt::{Item, Parser, argh, opth};

use crate::ndfa::Edge;

fn main() -> Result<(), ErrMsg> {
    let cmd = Parser::new([
        opth('h', "Print this help message"),
        opth('n', "Print the intermediate ndfa"),
        argh("file", "File containing the rules"),
    ]);

    let mut fname = Option::None;
    let mut print_ndfa = false;

    for opt in cmd.parse() {
        match opt {
            Item::Opt('h', _) => {
                println!("{}", cmd.usage());
                return Ok(());
            }
            Item::Opt('n', _) => {
                print_ndfa = true;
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
    let mut machine = ndfa::AlmostMealyMachine::new();
    // recognize the end of file
    let done = machine.new_state();
    machine.state_mut(done).isfinal = true;
    machine.state_mut(machine.initial).edges.push(Edge {
        output: vec![0],
        to: done,
        when: 0,
        epsilon: false,
    });
    for (i, rule) in rules.into_iter().enumerate() {
        let ex = expr::parse_expr(rule.rule).map_err(|e| ErrMsg {
            msg: format!("{e}: {}", rule.rule),
        })?;
        machine = machine.add_rule(&ex.to_ndfa(), i + 1);
    }

    if print_ndfa {
        eprintln!("Non deterministic automata:\n{}", machine.repr());
    }

    // // Convert to DFA
    let machine = machine.to_dfa();

    // // Print the machine
    println!("{}", machine.repr());

    // Ok(())
    Ok(())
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
