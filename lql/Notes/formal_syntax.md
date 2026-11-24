# Draft of Formal Syntax

We need both statements and expressions:

- statements modify the environment, so they encompass variable assignment, function declaration, and any modifications made to the database (indexing, inserting)
- expressions return a value, so they encompass arithmetic and db queries
- We may want to distinguish db queries as their own thing, in the event we want to treat their results differently from other expressions.

I think those would be our primaries.
`Primary` is the starting symbol of every derivation.

```
Primary ::= Expression | Statement | Primary; Primary

Statement ::= Variable := Expression
            | Create(...)
            | Index(...)

Expression ::= ArithmeticExpr | Query

ArithmeticExpr ::= ...

Query ::= ...
```

Both "ArithmeticExpr" and "Query" are placeholders.
