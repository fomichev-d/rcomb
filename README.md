# rcomb
[![Version info](https://img.shields.io/crates/v/rcomb.svg)](https://crates.io/crates/rcomb) [![Docs](https://img.shields.io/docsrs/rcomb)](https://docs.rs/rcomb/latest)

Combinatorial objects, traits, collections implemented in Rust.

The core traits are:
- `CombEq` - combinatorial objects with equality up to isomorphism;
- `CombGrad` - graded combinatorial objects;
- `CombEnum` - enumerable graded combinatorial objects;
- `CombCan` - combinatorial objects admitting a canonical representation.

Current object coverage includes:
- chord diagrams;
- graphs;
- intersection graphs;
- framed graphs;
- embedded graphs;
- multigraphs;
- cyclic orders;
- permutations.

There are also:
- `CombMap`/`CombSet` for maps and sets involving combinatorial objects;
- `CombIndex`/`HashIndex` for indexing sets of objects;
- CSV import/export for combinatorial collections;
- `BitVector`, `BTreeVector`, `SparseVector`.

## License

Licensed under either of

 * Apache License, Version 2.0
   ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
 * MIT license
   ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
