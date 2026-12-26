use crate::rules::Rule;

pub struct CExample;

impl super::ExampleGenerator for CExample {
    fn write(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        machine: &crate::dfa::MooreMachine,
        rules: &[Rule<'_>],
    ) -> std::fmt::Result {
        // write the prelude
        writeln!(f, "/* example program that parses the provided cli arg */")?;
        writeln!(f, "#include <stdio.h>")?;
        writeln!(f, "#include <stdlib.h>")?;
        writeln!(f, "#include <assert.h>")?;
        writeln!(f, "#include <stdbool.h>")?;
        writeln!(f, "#include <string.h>")?;
        writeln!(f, "")?;
        writeln!(f, "#define PEEK args[1][i]")?;
        writeln!(f, "#define ADVANCE i = i>=len ? i : i+1")?;
        writeln!(f, "")?;
        writeln!(f, "int main(int argc, char **args) {{")?;
        writeln!(f, "  int i = 0, state = {};", machine.initial)?;
        writeln!(f, "  int mark = -1, markat = -1, len;")?;
        writeln!(f, "  bool emit = false, done = false;")?;
        writeln!(f, "")?;
        writeln!(f, "  if(argc!=2) {{")?;
        writeln!(f, "    fprintf(stderr, \"Usage: %s TEXT\\n\", args[0]);")?;
        writeln!(f, "    return EXIT_FAILURE;")?;
        writeln!(f, "  }}")?;
        writeln!(f, "")?;
        writeln!(f, "  len = strlen(args[1]);")?;
        writeln!(f, "")?;
        writeln!(f, "  while(!done){{")?;
        writeln!(f, "    switch(state){{")?;

        for (i, state) in machine.states.iter().enumerate() {
            writeln!(f, "    case {}:", i)?;

            if i == machine.initial {
                writeln!(f, "    /* initial */")?;
                writeln!(f, "    if(PEEK == 0){{ done = true; break; }}")?;
                writeln!(f, "")?;
            }

            if let Some(lbl) = state.label {
                writeln!(f, "    mark = {}; markat = i-1;", lbl)?;
            }

            writeln!(f, "    switch(PEEK){{")?;

            for edge in state.edges.iter() {
                writeln!(f, "    case {}: state = {}; break;", edge.when, edge.to)?;
            }
            if let Some(val) = &state.default {
                writeln!(
                    f,
                    "    default: if(PEEK==0) {{ emit = true; }} else {{ state = {}; }}",
                    val.to
                )?;
            } else {
                writeln!(f, "    default: emit = true;")?;
            }

            writeln!(f, "    }}")?;
            writeln!(f, "    break;")?;
            writeln!(f, "")?;
        }

        writeln!(f, "    default: assert(0); /* unreachable */")?;
        writeln!(f, "    }}")?;
        writeln!(f, "")?;
        writeln!(f, "    if(!emit){{")?;
        writeln!(f, "      ADVANCE;")?;
        writeln!(f, "      continue;")?;
        writeln!(f, "    }}")?;
        writeln!(f, "")?;
        writeln!(f, "    emit = false;")?;
        writeln!(f, "    if(mark==-1){{")?;
        writeln!(
            f,
            "      if(PEEK==0) fprintf(stderr, \"Unexpected: <EOF>\\n\");"
        )?;
        writeln!(
            f,
            "      else          fprintf(stderr, \"Unexpected: %c (%d)\\n\", PEEK, (int)PEEK);"
        )?;
        writeln!(f, "      return EXIT_FAILURE;")?;
        writeln!(f, "    }}")?;
        writeln!(f, "    switch(mark){{")?;

        for (i, rule) in rules.iter().enumerate() {
            write!(f, "    case {}:", i + 1)?;
            for evt in rule.actions.iter() {
                write!(f, " printf(\"{}\\n\");", evt)?;
            }
            writeln!(f, " break;")?;
        }

        writeln!(f, "    }}")?;
        writeln!(f, "")?;
        writeln!(f, "    /* reset state */")?;
        writeln!(f, "    mark = -1; i = markat; state = {};", machine.initial)?;
        writeln!(f, "")?;
        writeln!(f, "    ADVANCE;")?;
        writeln!(f, "  }}")?;
        writeln!(f, "")?;
        // the epiloge
        writeln!(f, "}}")?;

        Ok(())
    }
}
