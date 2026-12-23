# Project license decision

Owner approval is required. No project license was present in the audited repository. The following choices concern project code. Third-party inputs and historical research assets carry their own terms.

| Choice | Implications for Aleapix |
|---|---|
| MIT | Permissive commercial and proprietary integration, with preservation of copyright and license notices. No explicit patent grant comparable to Apache-2.0. |
| Apache-2.0 | Permissive integration, express patent provisions and termination conditions, notices and identification of changes where required. |
| MIT OR Apache-2.0 | Downstream users can satisfy either option. Common in Rust and provides flexibility for integrating the library into other projects. |
| GPL-3.0-only | Strong copyleft for distribution of covered combined works, normally requiring corresponding source and GPL terms. Private usage remains available. |

For a broadly reusable Rust library, dual licensing is recommended, subject to owner approval. The dependency declaration inventory is [here](../results/alpha-release/dependency-licenses.tsv). It includes permissive BSD, MIT, Apache, Zlib and Unicode terms. Several platform crates offer alternative LGPL or LLVM-exception options. For permissive redistribution select compatible options and preserve original notices, including native Zstandard's BSD licenses and unicode-ident's Unicode conditions. The inventory is a source-metadata audit, with notice review needed for redistribution. GPL selection also requires providing corresponding source for distributed covered binaries. The project's asset manifests remain separately licensed.

License summaries and original terms can be found at [MIT](https://choosealicense.com/licenses/mit/), [Apache-2.0](https://choosealicense.com/licenses/apache-2.0/) and [GPL-3.0](https://choosealicense.com/licenses/gpl-3.0/).

Decision status: approved by the repository owner in the release preparation conversation (MIT OR Apache-2.0). The dual license applies to project code. The root license texts and crate copies are included.
