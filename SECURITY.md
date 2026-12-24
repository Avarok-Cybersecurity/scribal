# Security Policy

## Supported versions

| Version | Supported |
|---|---|
| default branch (`main`) | yes |
| latest 0.x minor | yes |
| anything else | no |

Security fixes ship in a patch release of the latest minor version.

## Reporting a vulnerability

Please report privately, not in a public issue: open a private security advisory at
<https://github.com/Avarok-Cybersecurity/scribal/security/advisories/new>.

Include the scribal version or commit, the Rust version, and a minimal program that shows
the problem. Expect an acknowledgement within a few days. Fixes are developed privately and
disclosed with the patched release, crediting the reporter unless you prefer otherwise.

## Threat model

scribal converts untrusted HTML into text. Its Rust core performs no I/O and forbids `unsafe`
code; the Python extension is a thin PyO3 layer; the CLI reads one file or stdin and writes
stdout.

**In scope:**

- memory unsafety of any kind, including in a dependency we rely on;
- a crash, abort or Python exception other than those html2text 2025.4.15 raises for the same
  input (docs/spec/06-edge-cases.md);
- unbounded memory growth, a hang, or super-linear time on finite input;
- the CLI reading or writing anything other than its input and stdout.

**Out of scope:**

- Text in the output that came from the input. scribal does not sanitise: links, image URLs
  and text pass through as html2text passes them; treat the output as untrusted if the input was.
- Behaviour that matches html2text 2025.4.15 and is documented in `docs/COMPAT.md`.
