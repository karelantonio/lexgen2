# lexgen2

Super simple (yet barebones) lexer generator, with the only purpose
to generate lexers for some languages that are not so supported
by some lexers, like `flex(1)`.

It includes just a few features, and it expects you to do
the job of translating the resulting automata into your preferred
language.

This is not for everyone, if you want to do something usefull
you should probably not be using this, I also didn't make it
with other people in mind.

# Usage

Run `lexgen2 -h` to get a glimpse of what options it receives.

Let's make a lexer for an S-Expression-like language. First thing
to do is to create a rules file, it contains each rule (which are
a subset of regular expressoins) and the actions associated to it.
The actions is just a fancy name to the associated information that
you might use (using it to associate each token its token identifier
is the only case that comes to my mind rn).

The rules is just a list of rules, separated by one or more empty
line (empty, len=0, no spaces.) The first line of each rule contains
its expression (See `Rule expressions`).

Example `rules.txt` file:

```txt

\(
LPAR

\)
RPAR

[a-zA-Z_][a-zA-Z_0-9]*
ID

[0-9]+
NUM

"[^"]*"
STRING

( |\r|\n)+

```

This should recognize simple expressions like `(set a 10)`.

To test it, generate an example program and compile the result:

```
lexgen2 -e C rules.txt 2> sex.c
cc -o sex sex.c
echo '(set a 10)' | ./sex
```

The last line should print:

```txt
LPAR
ID
ID
NUM
RPAR
```

# Making your own lexer

TODO

# How it works

TODO

# Optimizations

TODO

# Optimizations on your side

TODO

# Known bugs

a lot

# Rule expressions

Rule expressions, the ones at the start of each block in
the `rules.txt` that you create, are defined by the following:

```
  atom : ANYCHAR except \  -> accepts ANYCHAR
       | '\' ANYCHAR       -> accepts ANYCHAR
       | '(' group ')'     -> accepts the same as group
       | '[' class ']'     -> accepts the same as class
       | atom '|' atom     -> accepts if either left one or right one accept
                    ^-> conmutative and associative, so order does not matter

  anyclass : class_item '-' class_item class
                            ^-> accepts anything in that range then whatever class accepts
           | class_item  class     -> accepts class_item then class
           |                       -> accepts empty

  class : '^' any_class     -> accepts anything that any_class does NOT accept
        | any_class         -> accepts anything that class accept

  group : atom group    -> accepts atom then whatever group accepts
        |               -> accepts empty sequence

  first_line_of_rule : group <EOL>
```

# License

Under MIT, you can do anything except bad things

