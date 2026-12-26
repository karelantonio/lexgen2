use std::str::Lines;

#[derive(Debug)]
pub struct Rule<'a> {
    pub rule: &'a str,
    pub actions: Vec<&'a str>,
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

    // this should be TCO'd
    parse_rules_rec(lines, outp);
}
