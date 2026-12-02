# isni-rs

[![Continuous Integration](https://github.com/deutsche-nationalbibliothek/isni-rs/actions/workflows/ci.yaml/badge.svg)](https://github.com/deutsche-nationalbibliothek/isni-rs/actions/workflows/ci.yaml)
[![License](https://img.shields.io/github/license/deutsche-nationalbibliothek/isni-rs?color=blue)](./LICENSE)

The goal of the project is to keep simple things simple: The core component of
the `isni` crate is the parsing of an [International Standard Name Identifier]
(ISNI), which includes its validation (checksum verification). The error
reporting provides details about the underlying error if an ISNI cannot be
parsed. Finally, the ISNI can be converted back into a string.

This project is developed by the Metadata Department of the [German National
Library] (DNB). It is used for data analysis and for automating metadata
workflows (data engineering) as part of automatic subject indexing.

## Example

```rust
use isni::Isni;

let isni = Isni::new("0000000470973385")?;
println!("isni = {0000000470973385}");
```

## Contributing

All contributors are required to "sign-off" their commits (using `git commit
-s`) to indicate that they have agreed to the [Developer Certificate of
Origin][DCO].

## License

This project is licensed under the [European Union Public License 1.2][EUPL].

[DCO]: https://developercertificate.org
[EUPL]: ./LICENSE
[German National Library]: https://dnb.de/
[International Standard Name Identifier]: https://en.wikipedia.org/wiki/International_Standard_Name_Identifier
