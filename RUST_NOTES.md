# Rust Notes

Concepts used in the LeetCode solutions, with small examples.

## usize

An unsigned integer (never negative) sized for the computer's address width, usually 64 bits.
Rust requires `usize` for indexing and for lengths and counts.

```rust
let n: usize = 3;
let v = vec![10, 20, 30];
println!("{}", v[n - 1]); // indexes need usize
```

## Fixed-size arrays: `[value; count]`

`[0usize; 256]` creates 256 copies of `0`, all of type `usize`.
The size is fixed at compile time and the array lives on the stack, so no heap allocation is needed.

```rust
let table = [0usize; 4]; // [0, 0, 0, 0]
let mut seen = [false; 128]; // 128 booleans, all false
seen[97] = true;
```

## Strings: `chars()` and `as_bytes()`

- `s.chars()` yields whole characters (Unicode). Safe for any text.
- `s.as_bytes()` yields the raw bytes as `&[u8]` with no copy. For plain ASCII, one letter is one byte.
- You can't index a `String` with `s[i]`, because a character can take several bytes.

```rust
let s = String::from("héllo");
println!("{}", s.chars().count()); // 5 characters
println!("{}", s.as_bytes().len()); // 6 bytes (é takes 2)
```

## Vec and `collect()`

`collect()` gathers an iterator into a collection. A `Vec` gives O(1) access by index.

```rust
let chars: Vec<char> = "abc".chars().collect();
println!("{}", chars[1]); // b
```

## iter(), enumerate(), and destructuring

- `.iter()` yields each item in order, borrowing it.
- `.enumerate()` pairs each item with its index: `(0, item), (1, item), ...`.
- `&b` in a pattern strips the reference, so `b` is a plain value.

```rust
let word = "abba";
for (i, &b) in word.as_bytes().iter().enumerate() {
    println!("{i} {b}"); // 0 97, 1 98, 2 98, 3 97
}
```

## HashSet

A collection of unique values with fast membership checks (O(1) on average).

```rust
use std::collections::HashSet;

let mut set = HashSet::new();
set.insert('a');
println!("{}", set.contains(&'a')); // true
set.remove(&'a');
println!("{}", set.contains(&'a')); // false
```

## for over a range vs while

- `for i in 0..n` visits `0, 1, ..., n-1` exactly once. `0..n` excludes `n`.
- `while cond { ... }` repeats until `cond` is false, when the number of steps is unknown in advance.

```rust
for i in 0..3 { print!("{i} "); } // 0 1 2
let mut x = 5;
while x > 0 { x -= 2; } // runs 3 times, ends at -1
```

## max() and casting with `as`

- `a.max(b)` returns the larger of two values of the same type.
- `as` converts between numeric types. It can truncate or wrap, so use it only when the value is known to fit.

```rust
let best: usize = 0;
let best = best.max(7); // 7
let answer = best as i32; // 7
```
