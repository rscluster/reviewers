# Security policy

## Reporting a vulnerability

Use [Report a vulnerability](https://github.com/rscluster/reviewers/security/advisories/new)
to contact the maintainer privately. If the private form is unavailable,
contact the maintainer privately and ask for a secure reporting channel.

Include the affected version, a minimal input that reproduces the issue, the
observed behavior and the expected behavior. Avoid attaching sensitive
documents; reduce them to the smallest reproducer that still triggers the
problem.

## Supported versions

Security reports are investigated against the latest published release and the
current `main` branch. Development branches and unreleased builds are intended
for review and testing.

## Threat model

`reviewers` inspects caller-provided text in memory. It performs no filesystem
or network access, has no external dependencies and forbids unsafe code.

Relevant security concerns are therefore limited to the validation code itself:

- panics, integer overflows or out-of-bounds indexing triggered by crafted
  input;
- excessive CPU or memory consumption on adversarial documents;
- incorrect validation results that could give a false sense of safety to a
  caller relying on a format's health check.

The crate is a lightweight structural and lexical linter, not a full parser or
sanitizer. Do not use validation as a substitute for safe rendering, signature
verification or loading untrusted data with the appropriate parser.
