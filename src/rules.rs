use std::str::Lines;

pub struct Rule<'a> {
    rule: &'a str,
    actions: Vec<&'a str>,
}

pub fn parse_rules<'a>(txt: &'a str) -> Vec<Rule<'a>> {
    let mut outp = Vec::new();
    parse_rules_rec(txt.lines(), &mut outp);
    outp
}

fn parse_rules_rec<'a>(mut lines: Lines<'a>, outp: &mut Vec<Rule<'a>>) {
    let Some(line) = lines.next() else {
        return;
    };

    if line.is_empty() {
        return parse_rules_rec(lines, outp);
    }

    let mut actions = vec![];

    while let Some(act) = lines.next()
        && !act.is_empty()
    {
        actions.push(act);
    }

    outp.push(Rule {
        rule: line,
        actions,
    });
}
