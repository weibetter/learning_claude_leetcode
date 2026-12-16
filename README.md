# Starting This Rust Project
```
cargo init
```

# LeetCode with Emotions
## How to read the LeetCode problems

Read the parts in this order:

1. Constraints first. They tell you how fast the solution must be. n <= 10^5 means O(n) or O(n log n); O(n²) will time out. Your file's 105 is probably 10^5 with the superscript lost in the paste.
2. The task sentence. Find the exact thing to return (length, index, boolean, the list itself). Watch the wording: "substring" means contiguous, while "subsequence" means characters can be skipped.
3. Examples. Treat them as the spec. Trace one by hand before writing code.
4. Edge cases. Look at the constraints for empty input, all-same characters, minimum and maximum sizes, and negative numbers.
5. Plan before coding. Write the brute-force idea first, then ask whether repeated work can be avoided. Name the pattern if you recognize it (for example, sliding window, two pointers, hash map).