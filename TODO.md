# TODO

- [x] Parser

- [x] Data Parser (CSV)

- [x] TypeBinder

- [x] Semantic analyzer

- [x] Data adapter for CSV

- [x] DataBinder

- [x] Data validation

- [ ] Bugs

  - [x] `TypeBinder` produces wrong paths for custom types inside records.
        `bind_custom` is the only `bind_*` method that doesn't pop the path segment
        that led to it.
        
        ```
        .typedef (Address :Record<{"city" :Str}>)
        .typedef (Row :Record<{"addr" :Address "id" :Int}>)
        ```

        gives `[Root, Field("addr"), Field("id")]` for id instead of `[Root, Field("id")]`.
        Tests don't catch catch it, and it would feed wrong field_ids to the compiler.

  - [x] `.get(@data, -1, "id")` panics at `semanalyzer/src/lib.rs:637` (`parse::<usize>().unwrap()`).
        A huge integer literal panics the same way. The comment says the AST guarantees the parse,
        but the lexer only checks the shape of an Int, not its sign or range.

  - [x] `run` mode panics if the schema has no `Data` `typedef` and the source never mentions `@data`.
        Repro: `.add(1, 2)` plus a schema without Data. The cause is
        `.get(Name::TYPE_ANNOT__SLOT_DATA).unwrap()` in `cli/src/lib.rs`.

  - [x] Exit code is 0 on file-system and argument errors. Only `handle_lang_err` calls `exit(1)`.
        `elise --mode=run --source-code=nope.eli …; echo $?` prints `0`.

  - [ ] Add a new crate called `elise`. It must expose what our cli/lib.rs does + other things
        main.rs needs. This is the public facing api for the program. cli crate has only main.rs and
        other things related to cli and depends only on elise crate.

        - [x] main.rs

        - [x] modules

        - [x] error_handling

        - [ ] modes

          - [x] run
          
          - [x] build
          
          - [ ] exec
          
          - [ ] validate

  - [ ] Split mode functions in elise/lib.rs into separate files.

  - [ ] Using quotes in csv cells breaks the parser and shows wrong error source code. Cell example:
        `say "hi"`. The error report shows the wrong file and source code. We need to add more context
        to what kind of source code LangErr was reported from.

        - [ ] each execution mode must return Result<RunOk, RunErr> where RunErr has LangErr +
              additional information like source code which was the one we reported our error with.

- [ ] Compiler

- [ ] VM

- [ ] Optimizations
    
    - [ ] Research on how to read files effectively
    
        - [ ] Read data file in chunks (streaming parser)

    - [ ] Maybe we don't want to store literal values in code structs like tokens etc
          but instead store Span and slice the source code on demand.
