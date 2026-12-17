# Lesson 13 — Lifetimes: References and the Grammar of "How Long"

Lesson 05 promised that references never dangle. Lesson 08 wrote `find_name<'a>`
and said "don't worry about the syntax yet". This lesson pays that debt: what
lifetimes are, what the syntax means, when you must write it — and when
elision writes it for you.

## Concepts covered

| Concept | Key idea |
|---|---|
| Why lifetimes exist | Golden rule 2 (Lesson 05): references never outlive their data. Lifetimes are the compiler's compile-time ledger that *proves* it. |
| Lifetime parameter | `fn f<'a>(x: &'a T)` — `<'a>` is a generic parameter over "how long", not over "what type". |
| Annotation = promise, not change | `&'a` only *describes* validity; it never changes how long anything lives. Zero runtime cost — pure compile-time bookkeeping (Lesson 10). |
| Elision rule 1 | Every elided input reference gets its own lifetime parameter. |
| Elision rule 2 | Exactly one input lifetime → assigned to every elided output (`fn first_word(s: &str) -> &str`). |
| Elision rule 3 | `&self` methods: self's lifetime is assigned to every elided output (`fn headline(&self) -> &str`). |
| When elision fails | Two+ input references and one output — the compiler refuses to *guess* which input the result borrows (`longest`). |
| Shared lifetime | `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str` — one `'a` for both inputs and output: the result lives only as long as the *shorter* input. |
| `'static` | "Lives as long as the whole program." String literals are `'static`; heap data never is. Thread APIs require `'static` captures — the deep reason Lesson 12's `move` closures exist. |
| Structs with references | `struct Excerpt<'a> { part: &'a str }` — the struct declares the lifetime its fields borrow; it can't outlive the data. |
| `'_` | Anonymous lifetime — "the compiler picks; I don't care which": `Vec<Pair<'_>>`. |
| You already use this | `split` (Lesson 09) returns borrowed `&str`s; Lesson 12's `Reading { sensor: &'static str }` needed no annotation because literals are `'static`. |

## Real-world notes

- You almost never *write* lifetimes by hand — elision handles most code. You write them when: a function takes multiple references and returns one, or a struct holds a reference.
- Annotations never change runtime behavior or value lifetimes — they're checked at compile time and vanish.
- If the compiler says *"does not live long enough"*: some borrow outlives its data. The fix is almost always **ownership** (return a `String`, not `&str`) or `.to_string()` — not a cleverer annotation.
- `'static` is a *bound* ("at least the whole program"), not a duration. You'll meet it in thread APIs and trait bounds (`T: 'static`).
- Borrowed-return APIs (`split`, `str::find`, parsers) are why `&str` appears everywhere in real Rust — and why types like `Pair<'a>` exist.

## Run it

From the repository root:

```bash
cargo run -p lifetimes
```

(or press the run button next to `main` in RustRover)

## Exercises

1. **The dangling probe.** In `why_lifetimes()`, uncomment the `dangling`
   function and read `error[E0515]: cannot return reference to local
   variable` — the dangling reference Lesson 05 promised about, caught at
   compile time. Comment it back.
2. **The wall elision hits.** In `elision()`, uncomment
   `longest_unannotated` and read `error[E0106]: missing lifetime
   specifier` — the compiler refuses to guess which input the output
   borrows from. Comment it back.
3. **The shorter input wins.** In `longest_case()`, move
   `println!("{result}");` outside the block and read *"does not live
   long enough"*. Explain in a comment WHY `result` can't outlive
   `string2` — then put it back.
4. **`'static`, enforced — and the real fix.** In `static_lifetime()`,
   uncomment `not_static()` and read `error[E0515]` — heap data is never
   `'static`. Then fix it the way real code does: change the signature to
   return `String` (owned data) and return `owned` directly. Notice the
   answer was ownership, not a cleverer annotation. Comment it back.
5. **Excerpt escape.** In `structs_with_lifetimes()`, uncomment the
   block and read *"does not live long enough"* — an `Excerpt` can't
   outlive the text it borrows. Comment it back.
6. **Lookup with one lifetime.** Write
   `fn value_of<'a>(pairs: &[Pair<'a>], key: &str) -> Option<&'a str>`
   (hint: `pairs.iter().find(|p| p.key == key).map(|p| p.value)`) and
   use it in the capstone. Notice you needed only ONE lifetime
   parameter: the returned value borrows from the pairs' *data* (`'a`),
   not from the slice itself.
7. **Own it.** `Pair`s can't outlive `config`. Write
   `fn to_owned(pairs: &[Pair<'_>]) -> Vec<(String, String)>` that
   copies each pair into owned `String`s, and print the result after
   `config` has been dropped (move the call into a block that ends
   first). When would a real API need owned data? (Hint: storing it
   somewhere that outlives the input — a cache, a database row.)

## What's next

Lesson 14: smart pointers — `Box`, `Rc`, and `RefCell`: giving values a
home beyond the stack, and shared mutable state done right.
