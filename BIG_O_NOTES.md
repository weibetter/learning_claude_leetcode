# Big-O Notes (plain English)

Big-O answers one question: **when my pile of stuff gets bigger, how much more work do I have to do?**

It is not about exact seconds. It is about the *shape* of how the work grows.

## Key words

- **n**: how many things there are. Items in a list, names in a phone book, cards on a table.
- **f(n)**: a formula for how much work you do with `n` things. For example, "touch each card once" is `f(n) = n`.
- **O(f(n))**: "the work grows about as fast as f(n)." We drop the exact numbers and keep only the growth pattern.

Example: a job that takes `2n + 5` steps is `O(n)`. The `2` and the `+ 5` are details. What matters is that it grows in a straight line as `n` grows.

```
Exact work:      2n + 5   ->  10 items: 25 steps,  1000 items: 2005 steps
Big-O (keep):    O(n)     ->  "grows in a straight line"
```

## The doubling test

The easiest way to read Big-O is to ask: **if I double the number of things, what happens to the work?**

```
Class       Name          Double n and the work...        Everyday picture
---------   -----------   -----------------------------   ------------------------------
O(1)        constant      stays the same                  grab the 5th item from a shelf
O(log n)    logarithmic   goes up by ONE step             guessing a number in 1 to 1000
O(n)        linear        doubles                         reading every name in a list
O(n log n)  linearithmic  a bit more than doubles         sorting a deck of cards
O(n^2)      quadratic     quadruples (x4)                 shaking hands with everyone
```

Visualized as work vs. number of items:

```
work
 |                                          *  O(n^2)  (explodes)
 |                                    *
 |                              *
 |                        *
 |                  *   .  .  .  .  .  .  .  O(n)     (straight line)
 |            *  .
 |      *  .      . . . . . . . . . . . . . . O(log n) (flattens out)
 | * .  . . . . . . . . . . . . . . . . . . . O(1)     (flat forever)
 +-------------------------------------------------- n (items)
```

The key takeaway: `O(log n)` barely moves, `O(n)` moves in step with the pile, and `O(n^2)` runs away.

## What "log" means

In these notes, `log` means **log base 2**. Here is the everyday meaning:

> **log2(n) = how many times can I cut n in half before I get down to 1?**

Walk through 16 items:

```
16 items
  16 -> 8 -> 4 -> 2 -> 1
      cut   cut   cut   cut      <- 4 cuts
```

So `log2(16) = 4`.

Another way to say it: `log2(n)` asks "how many 2s do I multiply together to get n?" Since `2 x 2 x 2 x 2 = 16`, the answer is 4.

Real-world feel for big numbers:

```
1,000        -> about 10 cuts
1,000,000    -> about 20 cuts
1,000,000,000 -> about 30 cuts
```

A million names in a phone book takes about 20 "is it before or after?" checks to find one name. That is why `O(log n)` is so powerful.

### Why it's called "halving"

An algorithm is `O(log n)` when each step throws away about half of what is left. Think of the number-guessing game:

```
I'm thinking of a number from 1 to 16.

Guess 8  -> "higher"  -> throw away 1..8     (left: 9..16, 8 numbers)
Guess 12 -> "lower"   -> throw away 13..16   (left: 9..11, 3 numbers)
Guess 10 -> "higher"  -> throw away 9..10    (left: 11, 1 number)
Guess 11 -> found it!
```

Binary search does exactly this.

### The base doesn't matter

`log2`, `log10`, and `ln` only differ by a fixed multiplier. Constants are dropped in Big-O, so they all count as `O(log n)`.

## What "m + n" means

Some problems take two lists. We name their sizes:

- `m` = how many items are in the first list
- `n` = how many items are in the second list
- `m + n` = total items across both lists combined

So `O(log(m + n))` means: "the work grows with the logarithm of the combined total." Doubling the total adds only one more step.

## Why this matters for the median problem

The problem asks for an answer in `O(log(m + n))`. Here are three ways to find the median of two sorted lists:

| Approach                       | Everyday version                                  | Big-O            | Fast enough? |
|--------------------------------|---------------------------------------------------|------------------|--------------|
| Combine and sort               | Dump all cards in a pile and re-sort everything   | O(m+n log(m+n)) | No           |
| Merge two sorted lists         | Walk through every card, one at a time            | O(m+n)          | No           |
| Binary search a partition      | Peek at a few spots, throw away half each time    | O(log(min(m,n)))| Yes          |

Picture the two lists as stacks of sorted cards:

```
List A:  1  3  5  7  9 11 13 15 17 19
List B:  2  4  6  8 10 12 14
```

- **Merge** reads every card in both stacks. That is `m + n` steps.
- **Binary search** only looks at a handful of positions. Each look rules out about half the remaining candidates, so it never has to read most of the cards.

Searching the shorter list gives `O(log(min(m, n)))`. Since the shorter list is never longer than the two combined, this fits inside `O(log(m + n))`.

## Cheat sheet

| What the code does                        | Everyday version                         | Big-O      |
|-------------------------------------------|------------------------------------------|------------|
| Look up by position or key                | Grab item #5 off a shelf                 | O(1)       |
| Keep halving the search space             | Guess-the-number game                    | O(log n)   |
| Visit each item once                      | Read every name in a list                | O(n)       |
| Sort, then visit each item once           | Sort a deck, then go through it          | O(n log n) |
| Loop inside a loop over the same items    | Everyone shakes hands with everyone      | O(n^2)     |

## Common misunderstandings

- **"O(log n) is always faster."** It wins when the pile is big. For a tiny pile, a simple approach can be quicker because the clever method has setup overhead. Like a fancy GPS that takes a minute to load when you only need to drive one block.
- **"Big-O tells me the exact time."** It tells you how the time *grows*, not the actual seconds. It's like knowing a car uses more gas on longer trips without knowing exactly how much gas a specific trip will use.
- **"Constants don't matter, so ignore them."** For the *class* (O(n) vs O(n^2)), yes, they're dropped. In real programs, a 3x difference in constants can still be the difference between a fast app and a slow one.
