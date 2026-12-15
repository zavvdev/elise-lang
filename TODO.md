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

  - [x] Using quotes in csv cells breaks the parser and shows wrong error source code. Cell example:
        `say "hi"`. The error report shows the wrong file and source code.

  - [x] CsvDataParser recognizes bool and null by case insensivity, so True and true become valid
        boolean expressions. But adapter does not transform them to lower case, so Prelude treats
        `true` as bool and `True` as identifier. Transform null and bool values in adapter to lowercase.

  - [x] `.add` with no parens is accepted as a zero-argument call, because the call loop never requires a `(`

  - [x] `TypeBindingMap`, `DataBindingMap` and `AliasedTypeBindings` are `std::HashMap` with a random seed.
         Anything the compiler iterates (`field_id` assignment, record emission) can differ between runs.
         Use `IndexMap` (or `BTreeMap`), or store record fields as an ordered `Vec`.

  - [x] `BindingPath(pub Vec<Segment>)` with a `Root` variant needs `is_valid`, guarded `push`/`pop`, and
        `Option` returns from `prepend`/`strip` to protect the invariant. If the empty path *is* the root
        and `Root` leaves the enum, all of that disappears. `prepend` becomes concatenation, `strip`
        becomes `strip_prefix`, and `Display` can still print `[Root, …]`.
  
  - [ ] `typedef_mode: bool` should be `enum Mode { Schema, Source }`.

  - [ ] `call_get__build_binding_path(…, type_access_only: bool)` can build one `Vec<AccessSegment>` in a
         single pass and derive both paths from it.

- [ ] Compiler

- [ ] VM

- [ ] Optimizations
    
    - [ ] Research on how to read files effectively
    
        - [ ] Read data file in chunks (streaming parser)

    - [ ] Maybe we don't want to store literal values in code structs like tokens etc
          but instead store Span and slice the source code on demand.
    
    - [ ] Get rid of `clone` calls    

        - [ ] `infer_type_binding` clones a whole `TypeBinding` for every `@data` and `.get`, and `AAstNodeCallGet`
                stores a stripped copy per call. Share it with `Rc<TypeBinding>`?
      
    - [ ] Since we translate csv into elise source code, when parser or semanalyzer on that translated
          source code emits errors, we don't have an information about error location.
