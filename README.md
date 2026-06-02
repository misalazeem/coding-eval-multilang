# Sample 3: One problem, three languages, three verifiers

The same coding problem written as an evaluable task in Python, TypeScript, and Rust. Each language has its own reference solution, its own test suite, and its own calibration notes. The whole point is to show that test semantics stay consistent across languages, which is the part that breaks first when you try to scale an eval bundle from one runtime to many.

## What's in here

```
03-multi-language-verifier-bundle/
├── README.md           # this file
├── problem.md          # the problem, written once, shared by all three
├── python/
│   ├── reference.py
│   ├── test_intervals.py
│   ├── calibration.md
│   └── README.md
├── typescript/
│   ├── src/reference.ts
│   ├── test/intervals.test.ts
│   ├── package.json
│   ├── tsconfig.json
│   ├── calibration.md
│   └── README.md
└── rust/
    ├── Cargo.toml
    ├── src/lib.rs
    ├── tests/intervals.rs
    ├── calibration.md
    └── README.md
```

## The problem in one line

Given a list of `[start, end]` intervals, return them merged so that overlapping or touching intervals become one.

## Why I built it three times

Most coding tasks in an eval set start their life in one language, usually Python, and then somebody has to port them. The port is where the test cases drift. A boundary that's inclusive in the Python version becomes exclusive in the TypeScript version because the porter "fixed" it. The end-of-day-of-week edge case quietly stops being tested in Rust.

This bundle is the reverse process. I wrote the problem spec first, then implemented it three times against the same 15 test cases. The reference solutions look different, but every test case carries the same intent. That's the property a real multi-language eval bundle needs.

## How to run all three

```bash
# Python
cd python && pytest -v

# TypeScript
cd typescript && npm install && npm test

# Rust
cd rust && cargo test
```

Each subfolder's README has the longer version.

## What this is meant to show

If you hire me to build a multi-language coding eval, you get three things:

1. A spec written in plain language that a porter can follow without guessing.
2. A reference solution in each language that's idiomatic, not transliterated.
3. A shared test list with one row per case, so when someone asks "is case 7 the same in all three languages?", I can point at the row.
