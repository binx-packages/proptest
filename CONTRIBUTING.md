# Contributing to proptest

Thanks for helping! proptest is BinX's package for tests that make their own inputs, and find the smallest one that breaks a rule.

## Reporting a problem or an idea

Questions and open-ended ideas go to the [discussions board](https://github.com/orgs/binx-lang/discussions), shared by every BinX repository. For a bug or a concrete change, use the issue forms: they ask for what's needed to act on it (the rule, the message with its seed, what you expected, `binx --version`). Search the issues first; it may already be there. A security problem goes to GitHub's private [Report a vulnerability](https://github.com/binx-packages/proptest/security/advisories/new) form, never a public issue.

## Pull requests

Every change comes with a test, and `./test.sh` passes: it runs the tests and requires every line of the package to run. Format with `binx fmt`, and say what changed in the README.

Three rules come before all others:

- **The search always ends.** A new way to make an input smaller only proposes a list of choices that is shorter, or as long and smaller (`running/shrinking.bx`).
- **A maker keeps its conditions**, whatever the choices are: also for a list of choices that nobody recorded. It never fails because of a choice.
- **The simplest value comes from the choice 0.** The first input of a test is all zeros.

A new maker goes into the file of its topic in `making/`, with a test of the values it gives and a test of the smallest one. A change that touches speed comes with the numbers of `bench/run.sh` before and after.

A change in how a maker takes its choices makes the kept inputs of everybody's `proptest.txt` mean something else. Say so in the pull request.

For anything bigger than a fix, open an issue first. One pull request per change.

Everything else (how to behave, what makes a good change) is in the [BinX contributing guide](https://github.com/binx-lang/compiler/blob/main/CONTRIBUTING.md).

## License of contributions

This repository is licensed under the [Apache License, Version 2.0](LICENSE). By sending a pull request, you agree that your contribution is licensed the same way (section 5 of the license), including its patent grant. Only send code you wrote yourself, or code whose license allows it.
