/*
 * Option<T> is Rust's way to say "a value might be missing".
 * It is an enum with two variants:
 *     enum Option<T> { Some(T), None }
 * Rust has no null, so the compiler forces you to handle the None case
 * before you can use the value inside Some.
 */
use std::collections::HashMap;

fn divide(a: i32, b: i32) -> Option<i32> {
    /*
     * Division by zero has no answer, so return None instead of crashing.
     * Some(x) wraps a real result.
     */
    if b == 0 {
        None
    } else {
        Some(a / b)
    }
}

fn first_word_len(s: &str) -> Option<usize> {
    /*
     * The ? operator: if the value is None, return None from this function
     * right away. If it is Some(x), unwrap it into `first`.
     * This only works because the function returns Option.
     */
    let first = s.split_whitespace().next()?;
    Some(first.len())
}

fn main() {
    /*
     * Create an Option with Some(value) or None.
     * Both are Copy here, so they can be used again after methods like map.
     */
    let some_num: Option<i32> = Some(5);
    let no_num: Option<i32> = None;
    println!("{:?} {:?}", some_num, no_num);

    /*
     * match is the most explicit way to read an Option.
     * Both arms must be written, so you cannot forget the None case.
     */
    match divide(10, 2) {
        Some(v) => println!("match: {v}"),
        None => println!("match: cannot divide by zero"),
    }

    /*
     * if let is shorthand for a match with one arm you care about.
     * The body runs only when the value is Some.
     */
    if let Some(v) = divide(9, 3) {
        println!("if let: {v}");
    }

    /*
     * unwrap_or gives the inner value, or a fallback when it is None.
     * Prefer this over unwrap(), which panics on None.
     */
    println!("unwrap_or: {}", divide(1, 0).unwrap_or(-1));

    /*
     * map runs a function only when the value is Some.
     * None passes through unchanged.
     */
    println!("map: {:?}", some_num.map(|x| x * 10));
    println!("map on None: {:?}", no_num.map(|x| x * 10));

    /*
     * Vec::get returns Option<&T> instead of panicking on a bad index.
     * Index 1 is in range, index 99 is not.
     */
    let v = vec![10, 20, 30];
    println!("get(1): {:?}", v.get(1));
    println!("get(99): {:?}", v.get(99));

    /*
     * Shows ? in action. A string with no words gives None.
     */
    println!("first_word_len: {:?}", first_word_len("hello world"));
    println!("first_word_len: {:?}", first_word_len("   "));

    /*
     * pop() returns Option<T>: Some(item) while the stack has items, None when empty.
     * while let keeps looping as long as the pattern matches.
     */
    let mut stack = vec![1, 2];
    while let Some(top) = stack.pop() {
        println!("popped {top}");
    }

    /*
     * Real life: a person may or may not have a middle name.
     * A forms app shows "(none)" when the field is empty.
     */
    let middle_name: Option<&str> = None;
    println!("Middle name: {}", middle_name.unwrap_or("(none)"));

    /*
     * Emotional: you sent a text and are waiting. The reply may not exist yet.
     * as_deref turns Option<String> into Option<&str> so unwrap_or can return a &str.
     */
    let mut last_reply: Option<String> = None;
    println!("Reply: {}", last_reply.as_deref().unwrap_or("...still waiting"));

    last_reply = Some(String::from("haha yes, see you Friday!"));
    if let Some(text) = &last_reply {
        println!("They replied: {text}");
    }

    /*
     * Real life: contacts. HashMap::get returns Option, so a missing name is safe to look up.
     */
    let mut contacts: HashMap<&str, &str> = HashMap::new();
    contacts.insert("Mom", "555-0100");
    contacts.insert("Pizza place", "555-0199");

    if let Some(number) = contacts.get("Mom") {
        println!("Calling Mom at {number}");
    }

    match contacts.get("Ex") {
        Some(number) => println!("Calling {number}"),
        None => println!("Not in contacts. Good."),
    }

    /*
     * Real life: find the first friend who is free to hang out.
     * find() returns Option<&T>, so an empty result is a normal outcome, not an error.
     */
    let friends = vec![("Sam", false), ("Priya", true), ("Leo", true)];
    match friends.iter().find(|(_, free)| *free) {
        Some((name, _)) => println!("{name} is free! Text them."),
        None => println!("Everyone is busy. Nap time."),
    }
}
