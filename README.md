# proptest

Tests that make their own inputs, for [BinX](https://binx-lang.org). You say what is always true. The package tries it on hundreds of inputs, and when one breaks the rule it shows you the smallest one that does.

```binx
import cart.{Line, decode, encode, sorted, with_taxes}
import proptest.{Any}

fn test_taxes() {
  proptest.always("taxes never make a bill cheaper", fn(any) {
    let bill = any.decimal_between(0.00, 10_000.00, 2)
    with_taxes(bill) >= bill
  })
}

fn test_sorting() {
  proptest.always("sorting twice is sorting once", fn(any) {
    let list = any.list(any.int)
    sorted(sorted(list)) == sorted(list)
  })
}

// How to make a value of your own: a function that asks `any` for its parts.
fn line(any: Any) -> Line {
  Line(item: any.text(), cents: any.int_between(0, 100_000))
}

fn test_encoding() {
  proptest.check("decoding gives the same cart back", fn(any) {
    let lines = any.list(fn() => line(any))
    assert_eq(decode(encode(lines)), lines)
  })
}
```

`binx test` runs them with your other tests. This `encode` writes `latte=525,croissant=350`, and the third test finds what nobody thought of:

```
"decoding gives the same cart back" isn't true for this input:

    any.list  [cart.Line { item: "=", cents: 0 }]

what went wrong: `==0` isn't a line

It was input 18. This is the smallest found, after 166 tries.
It's kept in proptest.txt, and runs first from now on. Keep that file with your code.
The same inputs again: PROPTEST_SEED=7 binx test
```

- **The smallest input**: one line with one letter, not forty lines of noise. A value from 10 to 20 never becomes 5 on the way.
- **Odd values come often**: 0, -1, the largest numbers, nothing, the same value twice, `NaN`, letters of several bytes, the night the clocks change.
- **Nothing is lost**: an input that broke a rule is kept in a file, as text, and tried first the next time.
- **Things that change**: lists of operations on the real thing and on a simple model, and the shortest list that breaks it.
- **It always ends**: a rule that never stops, or takes too much memory, is a broken rule and not a frozen computer.

## Installing

```sh
binx add github.com/binx-packages/proptest
```

It needs two permissions, which `binx add` writes into your binx.json: `files` for the file of kept inputs, and `environment` for `PROPTEST_SEED` and `PROPTEST_CASES`.

## Contents

- [Two ways to write a rule](#two-ways-to-write-a-rule)
- [Making values](#making-values)
- [Values of your own](#values-of-your-own)
- [Text from a pattern](#text-from-a-pattern)
- [About the input](#about-the-input)
- [Things that change](#things-that-change)
- [Running it again](#running-it-again)
- [Settings](#settings)
- [The report](#the-report)
- [Compared with Go and Rust](#compared-with-go-and-rust)
- [Speed](#speed)
- [How it works](#how-it-works)
- [Limits](#limits)
- [Tests](#tests)

## Two ways to write a rule

| | |
|---|---|
| `proptest.always(name, rule)` | The rule gives true or false |
| `proptest.check(name, rule)` | The rule uses `assert` and `assert_eq`, or calls what can fail. Write `fn(any) -> ! { ... }` when it has failing calls |

The name says what is always true, in your words. It's also what a kept input is found by, so give each rule its own.

Good rules to start with:

- **There and back**: decoding what was encoded gives the same thing.
- **Twice is once**: sorting, cleaning or rounding again changes nothing.
- **Two ways, one answer**: the fast function and the simple one agree.
- **Something stays**: sorting keeps the number of items, a transfer keeps the total.
- **It never stops the program**: any text is read, or refused with an error.

## Making values

A rule gets `any`, and asks it for values. Between two values, "both included" is always meant.

| | |
|---|---|
| `any.int()`, `any.int_between(1, 20)` | A whole number |
| `any.bool()` | true or false |
| `any.float()` | Any Float, `NaN`, the infinities and `-0.0` too |
| `any.finite_float()`, `any.float_between(0.0, 1.0)` | A Float without those |
| `any.decimal()`, `any.decimal_between(0.00, 99.99, 2)` | A Decimal; the last number is how many places |
| `any.text()`, `any.text_between(1, 20)` | A text of any letters, of so many letters |
| `any.text_of("ACGT", 1, 100)` | A text of these letters only |
| `any.text_like('[A-Z]\d[A-Z] \d[A-Z]\d')` | A text that a [pattern](#text-from-a-pattern) matches |
| `any.letter()` | One letter |
| `any.bytes()`, `any.bytes_between(4, 16)` | Bytes |
| `any.date()`, `any.date_between(first, last)` | A day, at midnight in UTC |
| `any.time()`, `any.time_between(first, last)` | A moment |

Several at once take the function that makes one: `any.int` as it is, or `fn() => any.int_between(1, 6)` when it needs numbers.

| | |
|---|---|
| `any.list(any.int)`, `any.list_between(1, 20, make)` | A list |
| `any.different(1, 5, make)` | A list with no item twice |
| `any.different_by(1, 5, make, fn(o) => o.id)` | A list where no two items have the same id |
| `any.map(any.text, any.int)`, `any.map_between(1, 5, key, value)` | A Map |
| `any.maybe(any.text)` | A value, or `none` |
| `any.one_of(["Montreal", "Laval"])`, `any.one_of(Status.all())` | One of these values |
| `any.either([any.text, fn() => "Léa"])` | What one of these makers gives |
| `any.weighted([proptest.Weight(9, fn() => 443), proptest.Weight(1, port)])` | The same, where the first comes nine times as often |
| `any.some_of(values)` | Some of these values, in the same order |
| `any.shuffled(values)` | The same values, in another order |
| `any.such_that(make, fits)` | A value for which `fits` is true. For a condition that most values pass: after 100 that don't, the input is left out |

**The first is the simplest.** When a rule breaks, the search goes toward the first of `one_of`, `either` and `weighted`, toward 0, `false`, `none` and the shortest list. So put the plain case first.

## Values of your own

A value of your own needs a function that makes one. It's plain code, so a value can be calculated from another one, or depend on it:

```binx
fn order(any: Any) -> Order {
  Order(
    id: any.int_between(1, 1_000_000),
    city: any.one_of(["Montreal", "Laval", "Longueuil"]),
    pay: any.one_of(Pay.all()),
    note: any.maybe(any.text),
    lines: any.list_between(1, 20, fn() => line(any))
  )
}

let o = any.value(fn() => order(any))
let even = any.int_between(0, 500) * 2
let lowest = any.int_between(0, 100)
let highest = any.int_between(lowest, 100)
```

All of these get smaller by themselves when a rule breaks, and `highest` never goes below `lowest`.

`any.value(fn() => order(any))` shows the order whole in the message, with its names. `order(any)` works too, and then the message has a line for each part.

An enum whose cases have fields is an `either`: `any.either([fn() -> Pay { Cash }, fn() => Card(any.text_like('\d{4}'))])`.

**A value that holds others like itself** takes `any.nested`: a leaf, and a branch that calls the function again. It ends at the `depth` of the settings.

```binx
enum Tree {
  Leaf(n: Int)
  Branch(left: Tree, right: Tree)
}

fn tree(any: Any) -> Tree {
  any.nested(fn() => Leaf(any.int()), fn() => Branch(tree(any), tree(any)))
}
```

## Text from a pattern

`any.text_like(pattern)` makes a text that the pattern matches from beginning to end. Write it in single quotes, so that `{` and `\` stay as they are.

| | |
|---|---|
| `abc`, `\.`, `\\` | These letters. A `\` before a sign takes its meaning away |
| `.` | Any letter but a new line |
| `[a-z]`, `[^a-z]` | One of these letters, or none of them |
| `\d` `\w` `\s`, `\D` `\W` `\S` | A digit (0 to 9), a letter of a word (a to z, A to Z, 0 to 9, `_`), a space; or not one |
| `\n` `\t` `\r` `\f` `\v`, `\x41`, `\u{e9}` | A letter by its name or number |
| `(ab)`, `(?:ab)`, `a\|b` | A group, one or the other |
| `*` `+` `?` | How often. `*` and `+` go up to 10 more than they must |
| `{2}`, `{2,}`, `{2,5}` | So often, 1,000 at most |

`^` at the beginning and `$` at the end change nothing. What needs to look at another place in the text (`\b`, `(?=...)`, `\1`) is refused, and the message says why.

## About the input

| | |
|---|---|
| `any.assume(day.month() != 2)` | Leaves this input out when it's false. When more than ten are left out for each one that counts, the test stops: make values that fit from the start |
| `any.count("an empty cart", lines.len() == 0)` | Counts the inputs for which it's true, for the report |
| `any.note("the text: {text}")` | A line of your own in the message of a broken rule |
| `any.named("price").int()` | A name for the value in the message, instead of `any.int` |

To see what was tested, end the test with `.show()`. It stops the test on purpose, because `binx test` shows nothing of a test that passes:

```binx
proptest.always("shown", fn(any) {
  let lines = any.list(fn() => line(any))
  any.count("an empty cart", lines.len() == 0)
  any.count("ten lines or more", lines.len() >= 10)
  true
}).show()
```

```
"shown" held for 200 inputs (17 ms, seed 7)
   56.5%  ten lines or more
    7.5%  an empty cart
```

`report.at_least(5, "ten lines or more")` stays in the test: it stops when fewer than 5 inputs in a hundred have the label.

## Things that change

For a cache, a cart or a queue, one input is a list of steps. Each step does the same to the real thing and to a simple model, and says when they differ. The state here is a type of yours with both:

```binx
type Both {
  real: Stack
  model: List[Int]
}

fn push(any: Any, both: Both) -> Both {
  var b = both
  let n = any.named("push").int()
  b.real.push(n)
  b.model.push(n)
  b
}

fn pop(_any: Any, both: Both) -> Both {
  var b = both
  let got = b.real.items.pop()
  let expected = b.model.pop()
  assert_eq(got, expected)
  b
}

fn test_stack() {
  proptest.check("the stack is like a list", fn(any) -> ! {
    let steps = [
      proptest.Step("push", push),
      proptest.Step("pop", pop, when: fn(both) => both.model.len() > 0)
    ]
    let _ = any.run_checking(Both(Stack(), []), steps, fn(both) {
      assert_eq(both.real.items.len(), both.model.len())
    })
  })
}
```

This stack has a mistake: it takes three items and forgets the fourth. The message has the shortest way there:

```
"the stack is like a list" isn't true for this input:

    step 1  push
      push    0
    step 2  push
      push    0
    step 3  push
      push    0
    step 4  push
      push    0

what went wrong: assert_eq failed: got 3, expected 4 (at cart_test.bx:163)
```

- `any.run(start, steps)` runs up to 50 or so steps and gives the last state.
- `any.run_checking(start, steps, always)` also calls `always` with the state at the start and after each step.
- `when` says in which states a step can come. Without it, in all of them.
- A step written on the spot needs the types of its parameters: `proptest.Step("clear", fn(any: Any, both: Both) => empty(both))`.

A real thing outside of the state, such as a file or a server, works too: make it new at the start of the rule, since the rule runs many times.

## Running it again

- **The same inputs**: `PROPTEST_SEED=7 binx test`, with the seed of the message. Or `seed: 7` in the settings.
- **More inputs**, before a release or during the night: `PROPTEST_CASES=100000 binx test --timeout 60`. A test makes no new input after `time_ms`, 5 seconds, unless you raise it.
- **The input that broke the rule** is in `proptest.txt`, in the folder of your binx.json. It's tried first the next time. Commit the file, and everybody tries it:

```
rule: decoding gives the same cart back
    any.list  [cart.Line { item: "=", cents: 0 }]
broke: `==0` isn't a line
choices: 1 1 92 0 0 0
```

The line `choices` is what makes the input again; the others are for you. After you change how a rule makes its values, the same choices give another input. That's harmless: delete the lines when they no longer mean anything.

**The file has the values of the input.** They are made up, unless your rule takes them from somewhere real. In a value shown with `any.value`, a field marked `#[Sensitive]` is hidden, there and in the message.

## Settings

```binx
proptest.Settings(cases: 5_000, size: 200, time_ms: 8_000).always("sorting keeps every number", fn(any) {
  let list = any.list(any.int)
  sorted(list).len() == list.len()
})
```

| | Default | |
|---|---|---|
| `cases` | 200 | How many inputs. Without it, `PROPTEST_CASES` counts |
| `seed` | a new one | Where all the inputs come from. Without it, `PROPTEST_SEED` counts |
| `size` | 50 | How long lists and texts often are. Some have none, a few have eight times as many |
| `depth` | 5 | How deep `any.nested` goes |
| `time_ms` | 5,000 | No new input after this. `binx test` gives a test ten seconds |
| `each_ms` | 2,000 | An input that takes longer breaks the rule: it may never end |
| `memory` | `"256 MB"` | An input that needs more breaks the rule, before your computer runs out |
| `shrink_tries`, `shrink_ms` | 5,000 and 2,000 | How often and how long to look for a smaller input. `shrink_tries: 0` doesn't look |
| `left_out` | 10 | How many inputs may be left out for each one that counts |
| `choices` | 100,000 | How much one input can ask for. A larger one is left out, so a loop that never stops asking ends |
| `file` | `"proptest.txt"` | Where broken inputs are kept. `""` keeps none |

A number that can't work, as `cases: 0`, stops the test and says what the setting takes.

## The report

`always` and `check` stop the test when the rule is broken, and give a `Report` when it holds. `Settings(...).look(name, rule)` gives the report in both cases, for a program that wants to look at it itself:

```binx
let report = proptest.Settings(file: "").look("small", fn(any) -> ! {
  if any.int_between(0, 100) > 9 {
    return Failed("too large")
  }
})
match report.broken {
  some(b) -> assert_eq(b.input[0].text, "10")
  none -> panic("it held")
}
```

| `Report` | |
|---|---|
| `is_fine()` | Whether the rule held and enough was tested |
| `held`, `left_out`, `ms`, `seed`, `rule` | How it went |
| `counts`, `percent(label)`, `at_least(percent, label)` | What `any.count` counted |
| `broken` | The input that broke the rule, or `none` |
| `gave_up` | Why too little was tested, or `""` |
| `text()`, `show()` | The report as text, and stopping the test to see it |

| `Broken` | |
|---|---|
| `input` | A list of `Shown`: `label`, `text`, `level` (deeper inside a step), and `printed` |
| `message` | What went wrong |
| `choices`, `number` | What makes the input again, and which one it was. 0: it came from the file |
| `tries`, `smaller` | How often a smaller one was looked for, and found |
| `steady` | False when the same input held the second time: the rule depends on more than its input |
| `file`, `not_kept` | Where it's kept, or why it isn't |
| `printed` | Whether BinX printed panics of its own before the message |

## Compared with Go and Rust

Go has testing/quick in its standard library and the package rapid; Rust has the crates proptest and quickcheck.

The table is from their documentation, read in December 2026.

| | here | quick | rapid | proptest | quickcheck |
|---|---|---|---|---|---|
| Finds a smaller input | yes | no | yes | yes | yes |
| It keeps the conditions of the maker | yes | - | yes | yes | your code |
| Values that depend on others, in plain code | yes | your code | yes | with `prop_flat_map` or a macro | your code |
| Text from a pattern | yes | no | yes | yes | no |
| Weights, recursive values, a part of a list | yes | your code | yes, without weights | yes | your code |
| Steps on something that changes | yes | no | yes | another crate | no |
| Broken inputs in a file that is tried first | yes | no | yes | yes | no |
| Counts of kinds of inputs | yes | no | no | no | no |
| A time limit for an input | always on | no | no | with `timeout` | no |
| A memory limit for an input | always on | no | no | no | no |
| Makes values of your own type by itself | no | yes | yes | with derive | with another crate |

| There | Here |
|---|---|
| `rapid.Check(t, func(t *rapid.T) { n := rapid.Int().Draw(t, "n") })` | `proptest.check("...", fn(any) { let n = any.named("n").int() })` |
| `t.Repeat(actions)` | `any.run(start, steps)` |
| `quick.Check(f, nil)` | `proptest.always("...", f)` |
| `proptest! { fn t(n in 0..10i64) { prop_assert!(...) } }` | `proptest.check("...", fn(any) { let n = any.int_between(0, 9) ... })` |
| `prop::collection::vec(any::<i64>(), 0..20)` | `any.list_between(0, 19, any.int)` |
| `prop_oneof![9 => a, 1 => b]` | `any.weighted([proptest.Weight(9, a), proptest.Weight(1, b)])` |
| `prop_map`, `prop_flat_map`, `prop_filter` | plain code, plain code, `any.such_that` |
| `prop_recursive` | `any.nested` |
| `prop_assume!(x)`, `TestResult::discard()` | `any.assume(x)` |

## Speed

On an Apple M1 with macOS, three runs of each, taking turns, the best one kept: `bench/run.sh`. "Tuned" is `binx build --unchecked`. Other programs were running (a load of 5 on 8 cores).

| | proptest | proptest (tuned) | Go | Rust |
|---|---|---|---|---|
| two numbers (ns an input) | 1,523 | 1,579 | 169 | 277 |
| a list of up to 50 numbers, sorted (ns an input) | 4,205 | 4,224 | 816 | 1,042 |
| a text of up to 50 letters (ns an input) | 4,229 | 4,245 | 495 | 1,499 |
| a number that is too large (µs a mistake) | 95 (20 of 20) | 96 (20 of 20) | - | 1 (20 of 20) |
| a list with a number that is too large (µs a mistake) | 177 (20 of 20) | 179 (20 of 20) | - | 6 (20 of 20) |
| the same number twice in a list (µs a mistake) | 297 (20 of 20) | 299 (20 of 20) | - | 19 (0 of 20) |

Go is testing/quick of Go 1.25.4, with a function that makes the values; Rust is the crate proptest 1.12.0 with Rust 1.100.1. rapid isn't measured: it wasn't on this computer. In brackets: for how many of 20 seeds the smallest input there is was found.

- **It's the slowest of the three**: 3 to 9 times slower than these two for each input. 200 inputs take a millisecond or less, so in most tests your own code decides how long it takes. The tests at the top of this page take about 10 ms each with `binx test`.
- **Where the time goes**: every input runs in a process of its own. That's what makes an `assert`, a loop that never ends and too much memory a message instead of the end of the test.
- **Finding the smallest input** takes a third of a millisecond or less here, and much less in Rust. For the same number twice in a list, Rust stopped at some number twice, and this package at `[0, 0]`.
- **Tuned** changes nothing you'd notice.

## How it works

- Every value is made from a list of choices, which are whole numbers: how many items, which letter, which of these cities. The seed gives the choices.
- To find a smaller input, the package changes the choices, never the values, and runs your rule again: fewer of them, or smaller ones. Your makers make the values as before, so every condition you wrote still holds, and what you calculate from a value follows along.
- Only a list of choices that is shorter, or as long and smaller, is taken. There are only so many of those, so the search ends, and the limits end it sooner.
- A smaller input must break the rule in the same place. Another mistake isn't mixed up with this one.
- The first input of every test is the simplest there is: 0, nothing, the first of each. Then they grow.

## Limits

- **A type of your own needs its function**, a line for each field. BinX has no way for a package to go through the fields of any type.
- **A panic above the message.** BinX prints every `assert` that fails, also during the search, and one more for each list or type that is shown. The message to read is the last one. A rule that gives true or false, or fails with `!`, prints fewer.
- **A shown value has 1,000 bytes or so** when it's a list, a Map or a type of yours. A longer one is cut, and says so.
- **What the rule prints, writes or sends happens for every input.** Give it a new folder or a new store each time.
- **Ask for the values before the rule starts processes of its own**, or in the same order every time: otherwise the same choices give another input.
- **It's the smallest input that was found**, not always the smallest there is.
- **It doesn't look at which lines ran** to choose its inputs, as a fuzzer does.
- **No text from a pattern as Bytes**, and `\d`, `\w` and `\s` make only the letters a to z, digits and spaces of ASCII.

## Tests

`./test.sh` runs the tests and requires every line of the package to run. Some of what they do:

- **Mistakes on purpose**, and what the smallest input must be, for many seeds: numbers, lists, texts, trees, dates, steps.
- **Conditions**: no maker gives a value outside of what was asked for, also while the search goes on.
- **A `#[Sensitive]` field** never shows, in the message or in the file.
- **Attacks**: a rule that never ends, one that takes all the memory, one that never stops asking for values, a broken or enormous file of kept inputs, patterns made to be large.

While it was made, 19,830 texts of 394 random patterns were also compared with Python's `re`: it matched every one.

## License

[Apache License, Version 2.0](LICENSE).
