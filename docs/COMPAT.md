# Compatibility with html2text 2025.4.15

This table lists every public name, setting, command-line flag and module of html2text
2025.4.15 and says whether scribal matches it. **same** means the same name, signature,
default and output. Where the output is concerned, that is checked by the golden corpus, the
differential tests and html2text's own test suite (see [04-proof](design/04-proof.md)).
**differs** means a documented difference.

To migrate, change the import:

```python
import scribal as html2text
```

The command is `scribal` instead of `html2text`. It takes the same flags and gives the same
output.

## Summary

| Area | Rows | same | differs | Detail |
|---|---:|---:|---:|---|
| Modules | 9 | 7 | 2 | [compat/modules.md](compat/modules.md) |
| Module-level names | 37 | 34 | 3 | [compat/modules.md](compat/modules.md) |
| `HTML2Text` methods and attributes | 33 | 28 | 5 | [compat/api.md](compat/api.md) |
| Settings | 35 | 35 | 0 | [compat/settings.md](compat/settings.md) |
| `config` constants | 45 | 31 | 14 | [compat/config-utils.md](compat/config-utils.md) |
| `utils` and `elements` names | 18 | 18 | 0 | [compat/config-utils.md](compat/config-utils.md) |
| Command-line flags and arguments | 39 | 38 | 1 | [compat/cli.md](compat/cli.md) |

## The differences

- **Version attributes.** `scribal.__version__` and `scribal._version.version` give
  scribal's own version (`(0, 1, 0)` and `"0.1.0"`). html2text gives `(2025, 4, 15)`.
  `scribal._version.compat_version` is `"2025.4.15"`, and `scribal --version` prints that.
- **Distribution and command name.** The wheel is `scribal`. It installs the module
  `scribal` and the command `scribal`. It does not ship a top-level `html2text` module, so
  nothing shadows an installed html2text. argparse names the program after the command, so
  usage and error lines say `scribal`.
- **Converter state.** html2text keeps about 45 parser and renderer attributes in
  `vars(HTML2Text())`, and their contents are not part of its contract. In scribal that
  state lives in the Rust core. Five read-only properties expose the parts that tests read:
  `abbr_title`, `abbr_data`, `abbr_list`, `acount` and `outcount`. Writing to them raises
  `AttributeError`. The other attributes are absent.
- **Regular-expression comments.** Four `config` patterns are VERBOSE:
  `RE_MD_BACKSLASH_MATCHER`, `RE_MD_DASH_MATCHER`, `RE_MD_DOT_MATCHER` and
  `RE_MD_PLUS_MATCHER`. They have the same flags and match the same text, but the comments
  inside the pattern strings are scribal's own, so `==` on the compiled patterns is false.
- **Changing `config` at run time.** In both libraries, changing a `config` constant that
  is a setting default changes the default of instances created afterwards, and changing
  `config.UNIFIABLE` changes how named entities are written. html2text also reads its
  regular expressions, `BOLD_TEXT_STYLE_VALUES` and `TABLE_MARKER_FOR_PAD` while it
  converts. scribal's Rust core has its own copies of those 14 constants, so changing them
  has no effect on scribal's output.
- **Internal helpers.** `handle_emphasis` and `previousIndex` are rendering helpers called
  only from inside html2text. scribal does that work in Rust and does not expose them.

## Behaviour not matched

One input shape is known to differ. It was found by fuzzing and is not in the golden corpus or
the upstream suite. An empty `<pre>` inside a list inside a block quote, followed by a nested
block quote, as in `<blockquote>x<ul><pre></pre><blockquote>`, gives the break
`'\n>\n>'`. html2text gives `'\n> \n> '`.
