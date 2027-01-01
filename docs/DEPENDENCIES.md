# Dependencies

Every other package that reaches your machine with scribal 0.1.1: all levels, what pip installs and
what is compiled into the wheel, 64-bit Linux. Both counted in the same way on 1 January 2027:

| | packages besides itself |
|---|---:|
| scribal 0.1.1 | 5 |
| html2text 2025.4.15 | 0 |

scribal has more than html2text, which is pure Python. The wheel installs no other package, but five crates are compiled
into it:

| Package | What it does here | Contains | Published by |
|---|---|---|---|
| `libc` 0.2.192 | Names of C types and functions for the Python binding | `unsafe`, build script | The Rust project |
| `memchr` 2.8.4 | Finds tags and entities in the text | `unsafe` | Andrew Gallant |
| `once_cell` 1.21.4 | Values set once, inside the Python binding | `unsafe` | Alex Kladov, Michal 'vorner' Vaner |
| `pyo3-ffi` 0.30.1 | Python's C interface, declared for Rust | `unsafe`, build script | David Hewitt |
| `pyo3` 0.30.1 | The binding between Rust and Python | `unsafe`, build script | David Hewitt, Nikolay Kim |

Four of the five come with PyO3, the binding between Rust and Python. Calling Python's C interface needs `unsafe` code,
which this project forbids in its own sources. memchr is the one chosen here; it is there for speed.

An exact pin (`scribal-md==0.1.1`) means that no later version reaches you before you choose it. The wheel already holds
the crates above, so nothing else is fetched.
