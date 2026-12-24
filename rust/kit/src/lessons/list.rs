//! The lessons. Each piece of code is written twice: as text for the window,
//! and as Rust that runs. tests/lessons.rs checks that the two are the same
//! code, and that the first choice of every question is what the code gives.

// The quiz code is meant to be simple rather than tidy, and some of it panics on purpose.
#![allow(clippy::all, unused, arithmetic_overflow, unconditional_panic)]

use super::{Cell, Code, Lesson, PANICS, Question};

fn ask(code: Code, choices: &'static [&'static str], why: &'static str) -> Question {
    Question::Code { code, choices, why }
}

fn pick(target: &'static str, choices: Vec<Code>, why: &'static str) -> Question {
    Question::Pick { target, choices, why }
}

pub fn lessons() -> Vec<Lesson> {
    vec![
        // Functions and choices
        Lesson {
            id: "closures",
            label: "Closures",
            title: "Closures: small functions in one line",
            group: "Functions and choices",
            before: &[],
            explain: &[
                "`|n| n * 2` is a closure: a small function without a name. It takes one value, calls it `n`, and gives back `n * 2`.",
                "You can keep one in a variable and call it like any other function. Mostly, though, you hand them to other functions, such as `.map()` and `.filter()`, which call them for you.",
                "With curly braces, a closure can have several lines: `|n| { let m = n + 1; m * 2 }`. The last line, the one without a semicolon, is what it gives back.",
            ],
            example: code!("let double = |n: i32| n * 2;
double(21)" => {
                let double = |n: i32| n * 2;
            } double(21)),
            questions: vec![
                ask(
                    code!("let add = |a: i32, b: i32| a + b;
add(2, 3)" => {
                        let add = |a: i32, b: i32| a + b;
                    } add(2, 3)),
                    &["5", "23", "(2, 3)"],
                    "`add` takes two values and gives back their sum.",
                ),
                ask(
                    code!(r#"let shout = |word: &str| format!("{word}!");
shout("hi")"# => {
                        let shout = |word: &str| format!("{word}!");
                    } shout("hi")),
                    &[r#""hi!""#, r#""hi""#, r#""!""#],
                    "The closure puts `!` after the word it gets.",
                ),
                ask(
                    code!("let limit = 10;
let too_big = |n: i32| n > limit;
too_big(12)" => {
                        let limit = 10;
                        let too_big = |n: i32| n > limit;
                    } too_big(12)),
                    &["true", "false", "12"],
                    "A closure can use the variables around it, such as `limit`. 12 is more than 10.",
                ),
                ask(
                    code!("let next = |n: i32| {
    let m = n + 1;
    m * 2
};
next(4)" => {
                        let next = |n: i32| {
                            let m = n + 1;
                            m * 2
                        };
                    } next(4)),
                    &["10", "9", "8"],
                    "First `m` is 4 + 1, which is 5. The last line, `m * 2`, has no semicolon, so it's what the closure gives back: 10.",
                ),
            ],
            code: &["(|", "move |", "= |"],
            signature: &["dyn Fn", "impl Fn"],
            hint: &["(|"],
        },
        Lesson {
            id: "match",
            label: "match",
            title: "match: one arm for each case",
            group: "Functions and choices",
            before: &[],
            explain: &[
                "`match` compares a value with one pattern after another. The first pattern that fits wins, and its arm, `pattern => result`, gives the answer.",
                "`_` fits anything, so it goes last and catches everything else. `|` means “or”: `1 | 2 => …` fits 1 and 2.",
                "An arm can have a test after its pattern too: `n if n > 10 => …` fits only when the test is true.",
                "Rust checks that the arms cover every possible value, so you can't forget one.",
            ],
            example: code!(r#"let n = 3;
match n {
    0 => "none",
    1 => "one",
    _ => "many",
}"# => {
                let n = 3;
            } match n {
                0 => "none",
                1 => "one",
                _ => "many",
            }),
            questions: vec![
                ask(
                    code!("let key = 'b';
match key {
    'a' => 1,
    'b' => 2,
    _ => 0,
}" => {
                        let key = 'b';
                    } match key {
                        'a' => 1,
                        'b' => 2,
                        _ => 0,
                    }),
                    &["2", "1", "0"],
                    "`'b'` fits the second arm.",
                ),
                ask(
                    code!(r#"let n = 7;
match n {
    1 | 2 | 3 => "small",
    _ => "big",
}"# => {
                        let n = 7;
                    } match n {
                        1 | 2 | 3 => "small",
                        _ => "big",
                    }),
                    &[r#""big""#, r#""small""#, "7"],
                    "7 isn't 1, 2 or 3, so it goes on to `_`, which fits anything.",
                ),
                ask(
                    code!(r#"let score = 25;
match score {
    s if s >= 20 => "win",
    _ => "try again",
}"# => {
                        let score = 25;
                    } match score {
                        s if s >= 20 => "win",
                        _ => "try again",
                    }),
                    &[r#""win""#, r#""try again""#, "25"],
                    "The arm `s if s >= 20` fits when its test is true, and 25 is at least 20.",
                ),
                ask(
                    code!("let found = Some(4);
match found {
    Some(n) => n * 10,
    None => 0,
}" => {
                        let found = Some(4);
                    } match found {
                        Some(n) => n * 10,
                        None => 0,
                    }),
                    &["40", "0", "Some(40)"],
                    "`Some(n)` fits a `Some`, and calls the value inside it `n`: 4 × 10 is 40.",
                ),
            ],
            code: &[" match "],
            signature: &[],
            hint: &["match #", " => "],
        },
        Lesson {
            id: "option",
            label: "Option",
            title: "Option: Some(value), or None",
            group: "Functions and choices",
            before: &[],
            explain: &[
                "Sometimes there is no answer: no tile at a cell, no move to make. Rust says so with an `Option`. It is either `Some(value)`, with the value inside, or `None`.",
                "You have to take the value out before you can use it. `if let Some(tile) = found { … }` runs only when there is one, and calls it `tile`.",
                "`let Some(tile) = found else { return … };` is the other way round: it stops the function when there's nothing, and goes on with `tile` when there is.",
                "`.is_some()` and `.is_none()` ask which one it is. `.unwrap_or(0)` gives the value, or 0 if there is none.",
            ],
            example: code!("let found: Option<i32> = Some(4);
found.is_some()" => {
                let found: Option<i32> = Some(4);
            } found.is_some()),
            questions: vec![
                ask(
                    code!("let found: Option<i32> = None;
found.unwrap_or(0)" => {
                        let found: Option<i32> = None;
                    } found.unwrap_or(0)),
                    &["0", "None", PANICS],
                    "There's nothing in `found`, so you get the 0 to fall back on.",
                ),
                ask(
                    code!("let found = Some(5);
found.unwrap_or(0)" => {
                        let found = Some(5);
                    } found.unwrap_or(0)),
                    &["5", "Some(5)", "0"],
                    "There is a value, so `unwrap_or` takes it out of the `Some`.",
                ),
                ask(
                    code!("let found = Some(3);
let mut total = 10;
if let Some(n) = found {
    total += n;
}
total" => {
                        let found = Some(3);
                        let mut total = 10;
                        if let Some(n) = found {
                            total += n;
                        }
                    } total),
                    &["13", "10", "Some(13)"],
                    "`found` holds a 3, so the `if let` runs, with `n` set to 3.",
                ),
                ask(
                    code!("fn double(found: Option<i32>) -> i32 {
    let Some(n) = found else { return -1 };
    n * 2
}
double(None)" => {
                        fn double(found: Option<i32>) -> i32 {
                            let Some(n) = found else { return -1 };
                            n * 2
                        }
                    } double(None)),
                    &["-1", "0", PANICS],
                    "With `None` there's no `n`, so the `else` part runs and returns -1 straight away.",
                ),
                ask(
                    code!("let a = Some(2);
let b: Option<i32> = None;
(a.is_some(), b.is_some())" => {
                        let a = Some(2);
                        let b: Option<i32> = None;
                    } (a.is_some(), b.is_some())),
                    &["(true, false)", "(false, true)", "(2, 0)"],
                    "`a` has a value in it and `b` hasn't.",
                ),
            ],
            code: &["Some(", "None", ".unwrap_or(", ".is_some", ".is_none", "if let ", "else { return"],
            signature: &["Option<"],
            hint: &["Some(", "None", ".unwrap_or(", "if let ", "else { return"],
        },
        Lesson {
            id: "get",
            label: ".get() and ?",
            title: ".get() and ?: when something might be missing",
            group: "Functions and choices",
            before: &["option"],
            explain: &[
                "`v[9]` panics when `v` has nothing at 9: the program stops. `v.get(9)` doesn't. It gives an `Option`: `Some(item)` when there is one, and `None` when there isn't.",
                "In a grid, `grid.get(row)` gives an `Option` with a whole row in it. To go on to a square, you need the row out of it first.",
                "That's what `?` is for. Inside a function that gives back an `Option`, `grid.get(row)?` takes the row out of the `Some`. If there's nothing, it stops the function right there, and the function gives back `None`.",
            ],
            example: code!("let v = vec![10, 20, 30];
v.get(1)" => {
                let v = vec![10, 20, 30];
            } v.get(1)),
            questions: vec![
                ask(
                    code!("let v = vec![10, 20, 30];
v.get(3)" => {
                        let v = vec![10, 20, 30];
                    } v.get(3)),
                    &["None", "Some(30)", PANICS],
                    "The last item is at 2. There's nothing at 3, so you get `None`, without a panic.",
                ),
                ask(
                    code!("let v = vec![10, 20, 30];
v[3]" => {
                        let v = vec![10, 20, 30];
                    } v[3]),
                    &[PANICS, "None", "30"],
                    "Square brackets panic when there's nothing there. `v.get(3)` would give `None` instead.",
                ),
                ask(
                    code!("let grid = vec![vec![1, 2], vec![3, 4]];
grid.get(1)" => {
                        let grid = vec![vec![1, 2], vec![3, 4]];
                    } grid.get(1)),
                    &["Some([3, 4])", "Some(3)", "[3, 4]"],
                    "Row 1 is there, so you get it, inside a `Some`.",
                ),
                ask(
                    code!("fn tens(grid: &Vec<Vec<i32>>, row: usize, col: usize) -> Option<i32> {
    let line = grid.get(row)?;
    let n = line.get(col)?;
    Some(n * 10)
}
let grid = vec![vec![1, 2], vec![3, 4]];
tens(&grid, 1, 0)" => {
                        fn tens(grid: &Vec<Vec<i32>>, row: usize, col: usize) -> Option<i32> {
                            let line = grid.get(row)?;
                            let n = line.get(col)?;
                            Some(n * 10)
                        }
                        let grid = vec![vec![1, 2], vec![3, 4]];
                    } tens(&grid, 1, 0)),
                    &["Some(30)", "Some(3)", "None"],
                    "Row 1 is `[3, 4]`, and its first number is 3. Both `?` find something, so the function goes on to the end: `Some(3 * 10)`.",
                ),
                ask(
                    code!("fn tens(grid: &Vec<Vec<i32>>, row: usize, col: usize) -> Option<i32> {
    let line = grid.get(row)?;
    let n = line.get(col)?;
    Some(n * 10)
}
let grid = vec![vec![1, 2], vec![3, 4]];
tens(&grid, 5, 0)" => {
                        fn tens(grid: &Vec<Vec<i32>>, row: usize, col: usize) -> Option<i32> {
                            let line = grid.get(row)?;
                            let n = line.get(col)?;
                            Some(n * 10)
                        }
                        let grid = vec![vec![1, 2], vec![3, 4]];
                    } tens(&grid, 5, 0)),
                    &["None", PANICS, "Some(0)"],
                    "There's no row 5, so `grid.get(row)?` stops the function in its first line, and it gives back `None`.",
                ),
            ],
            code: &[".get(", ")?"],
            signature: &[],
            hint: &[".get(", ")?"],
        },
        Lesson {
            id: "mut",
            label: "mut",
            title: "mut: values you may change",
            group: "Functions and choices",
            before: &[],
            explain: &[
                "In Rust, a variable can't change unless you say so. `let n = 1;` stays 1. `let mut n = 1;` may change: after `n += 2;` it's 3.",
                "The same goes for a Vec you push onto, or a board whose squares you set: it needs `mut` too.",
                "Some functions own the value they get, such as `fn flip(mut board: Board, cell: Cell) -> Board`. With `mut` in front, the function may change its own board, and then it gives the board back. `let mut board = board;` in the first line does the same.",
            ],
            example: code!("let mut lives = 3;
lives -= 1;
lives" => {
                let mut lives = 3;
                lives -= 1;
            } lives),
            questions: vec![
                ask(
                    code!("let mut n = 1;
n += 2;
n *= 10;
n" => {
                        let mut n = 1;
                        n += 2;
                        n *= 10;
                    } n),
                    &["30", "12", "1"],
                    "`n += 2` makes it 3, and `n *= 10` makes that 30.",
                ),
                ask(
                    code!("let mut grid = vec![vec![0, 0], vec![0, 0]];
grid[1][0] = 5;
grid" => {
                        let mut grid = vec![vec![0, 0], vec![0, 0]];
                        grid[1][0] = 5;
                    } grid),
                    &["[[0, 0], [5, 0]]", "[[0, 5], [0, 0]]", "[[5, 0], [0, 0]]"],
                    "`grid[1]` is the second row, and `[0]` the first square in it.",
                ),
                ask(
                    code!("let mut lights = vec![false, false, false];
lights[1] = !lights[1];
lights" => {
                        let mut lights = vec![false, false, false];
                        lights[1] = !lights[1];
                    } lights),
                    &["[false, true, false]", "[true, false, true]", "[false, false, false]"],
                    "`!` turns false into true, and only the light at 1 changes.",
                ),
                ask(
                    code!("fn add_one(mut list: Vec<i32>) -> Vec<i32> {
    list.push(1);
    list
}
add_one(vec![7])" => {
                        fn add_one(mut list: Vec<i32>) -> Vec<i32> {
                            list.push(1);
                            list
                        }
                    } add_one(vec![7])),
                    &["[7, 1]", "[1, 7]", "[7]"],
                    "The function owns `list`, so with `mut` it may push onto it. Then it gives the list back.",
                ),
            ],
            code: &["let mut "],
            signature: &["(mut ", ", mut "],
            hint: &["let mut ", "mut before"],
        },
        // Numbers
        Lesson {
            id: "as",
            label: "as",
            title: "Kinds of numbers: usize, i32, f64 and as",
            group: "Numbers",
            before: &[],
            explain: &[
                "Rust has several kinds of numbers. A `usize` is a whole number of 0 or more, for counting and for positions in a Vec. An `i32` is a whole number that can be below zero too, such as a column just off the board, -1. An `f64` has a decimal point: 0.25, 3.0.",
                "Rust doesn't mix them by itself. `as` turns one kind into another: `col as usize`, `len as i32`, `colors as f64`.",
                "From an `f64` to a whole number, `as` drops everything after the point: `2.9 as i32` is 2. To round to the nearest whole number instead, use `.round()` first. `.floor()` rounds down.",
            ],
            example: code!("let random = 0.7;
(random * 4.0) as usize" => {
                let random = 0.7;
            } (random * 4.0) as usize),
            questions: vec![
                ask(code!("7.9 as i32" => 7.9 as i32), &["7", "8", "7.9"], "`as` drops what comes after the point. It doesn't round."),
                ask(
                    code!("let n: usize = 3;
n as f64 / 2.0" => {
                        let n: usize = 3;
                    } n as f64 / 2.0),
                    &["1.5", "1", "1.0"],
                    "`n as f64` is 3.0, a number with a point, so the division keeps the half.",
                ),
                ask(
                    code!("let x: f64 = 2.5;
x.round()" => {
                        let x: f64 = 2.5;
                    } x.round()),
                    &["3.0", "2.0", "3"],
                    "`.round()` goes to the nearest whole number, and halfway goes up. It's still an `f64`, so it's written 3.0.",
                ),
                ask(
                    code!("let len: usize = 3;
len as i32 - 4" => {
                        let len: usize = 3;
                    } len as i32 - 4),
                    &["-1", PANICS, "1"],
                    "As an `i32`, 3 may go below zero: 3 - 4 is -1. As a `usize` it would panic.",
                ),
            ],
            code: &[" as usize", " as i32", " as f64", " as u8", " as u32", " as i64", "f64::from(", "::try_from(", ".floor()", ".round()"],
            signature: &[],
            hint: &[" as usize", " as i32", " as f64", " as u8", " as u32", "f64::from(", ".floor()", ".round()"],
        },
        Lesson {
            id: "below-zero",
            label: "Below zero",
            title: "Below zero: usize, saturating_sub and checked_sub",
            group: "Numbers",
            before: &["as"],
            explain: &[
                "A `usize` can't be below zero. So when a subtraction would go below zero, such as 2 - 3, the program panics: it stops with an error. (A program built with `--release` skips that check to run faster, and gives a huge number instead. That's wrong too, so it's best not to go below zero at all.)",
                "That's easy to miss in `v.len() - 1`: for an empty Vec, it's 0 - 1.",
                "`a.saturating_sub(b)` stops at zero instead: `2.saturating_sub(3)` is 0. `a.checked_sub(b)` gives an `Option`: `Some(answer)`, or `None` when it would go below zero.",
                "Or turn the numbers into `i32` first, which can go below zero.",
            ],
            example: code!("let a: usize = 2;
a.saturating_sub(5)" => {
                let a: usize = 2;
            } a.saturating_sub(5)),
            questions: vec![
                ask(
                    code!("let a: usize = 2;
a - 3" => {
                        let a: usize = 2;
                    } a - 3),
                    &[PANICS, "-1", "0"],
                    "2 - 3 would be -1, and a `usize` can't be below zero, so the program stops.",
                ),
                ask(
                    code!("let a: usize = 5;
a.saturating_sub(2)" => {
                        let a: usize = 5;
                    } a.saturating_sub(2)),
                    &["3", "0", "Some(3)"],
                    "5 - 2 doesn't go below zero, so it's an ordinary subtraction.",
                ),
                ask(
                    code!("let a: usize = 1;
a.checked_sub(4)" => {
                        let a: usize = 1;
                    } a.checked_sub(4)),
                    &["None", "Some(0)", PANICS],
                    "1 - 4 would go below zero, so `checked_sub` says `None`.",
                ),
                ask(
                    code!("let a: usize = 7;
a.checked_sub(3)" => {
                        let a: usize = 7;
                    } a.checked_sub(3)),
                    &["Some(4)", "4", "None"],
                    "7 - 3 is fine, so the answer comes in a `Some`.",
                ),
                ask(
                    code!("let empty: Vec<i32> = Vec::new();
empty.len().saturating_sub(1)" => {
                        let empty: Vec<i32> = Vec::new();
                    } empty.len().saturating_sub(1)),
                    &["0", PANICS, "-1"],
                    "The length is 0, and `saturating_sub` stops at 0 instead of panicking.",
                ),
            ],
            code: &["saturating_sub", "checked_sub", ".len() - 1"],
            signature: &[],
            hint: &["saturating_sub", "checked_sub", ".len() - 1"],
        },
        Lesson {
            id: "divide",
            label: "/ and %",
            title: "/ and %: divide, and what's left over",
            group: "Numbers",
            before: &[],
            explain: &[
                "With whole numbers, `/` divides and drops what's left over: `7 / 2` is 3, not 3.5. With `f64` numbers it keeps the decimals: `7.0 / 2.0` is 3.5.",
                "`%` gives what's left over: `7 % 2` is 1, because 7 is 2 + 2 + 2 + 1. It tells even numbers apart (`n % 2 == 0`), and it goes round in a circle: `(i + 1) % 4` counts 1, 2, 3, 0, 1, 2, …",
                "In a grid kept as one long list, `index / width` is the row and `index % width` the column.",
                "`n.pow(2)` multiplies `n` by itself: n × n.",
            ],
            example: code!("let n = 17;
(n / 5, n % 5)" => {
                let n = 17;
            } (n / 5, n % 5)),
            questions: vec![
                ask(code!("10 % 4" => 10 % 4), &["2", "2.5", "6"], "10 is 4 + 4 + 2, so 2 is left over."),
                ask(code!("9 / 2" => 9 / 2), &["4", "4.5", "5"], "Both are whole numbers, so `/` drops the half. (`9.0 / 2.0` would be 4.5.)"),
                ask(
                    code!("let players = 4;
let turn = 3;
(turn + 1) % players" => {
                        let players = 4;
                        let turn = 3;
                    } (turn + 1) % players),
                    &["0", "4", "1"],
                    "The players are 0, 1, 2 and 3. After the last one, it's player 0's turn again.",
                ),
                ask(
                    code!("let width = 4;
let index = 6;
(index / width, index % width)" => {
                        let width = 4;
                        let index = 6;
                    } (index / width, index % width)),
                    &["(1, 2)", "(2, 1)", "(1, 6)"],
                    "6 / 4 is 1, with 2 left over: row 1, column 2.",
                ),
                ask(
                    code!("let size: u32 = 5;
(size - 2).pow(2)" => {
                        let size: u32 = 5;
                    } (size - 2).pow(2)),
                    &["9", "6", "23"],
                    "5 - 2 is 3, and `.pow(2)` multiplies it by itself: 3 × 3 is 9.",
                ),
            ],
            code: &[" % ", " / ", ".pow("],
            signature: &[],
            hint: &[" % ", " / ", ".pow("],
        },
        Lesson {
            id: "min-max",
            label: "min and max",
            title: ".min(), .max(), .clamp() and .abs()",
            group: "Numbers",
            before: &[],
            explain: &[
                "`a.min(b)` gives the smaller of two numbers, and `a.max(b)` the bigger one. So `speed.min(10.0)` is never more than 10.",
                "`x.clamp(0, 9)` keeps `x` from 0 to 9: below 0 it gives 0, above 9 it gives 9.",
                "`x.abs()` drops the minus sign. So `(a - b).abs()` is how far apart two numbers are, whichever one is bigger.",
                "For a whole list, `.iter().max()` finds the biggest. It gives an `Option`, because an empty list hasn't got one.",
            ],
            example: code!("let speed: f64 = 14.0;
speed.min(10.0)" => {
                let speed: f64 = 14.0;
            } speed.min(10.0)),
            questions: vec![
                ask(
                    code!("let a: i32 = 8;
a.min(2)" => {
                        let a: i32 = 8;
                    } a.min(2)),
                    &["2", "8", "6"],
                    "2 is the smaller one.",
                ),
                ask(
                    code!("let x: i32 = 14;
x.clamp(0, 9)" => {
                        let x: i32 = 14;
                    } x.clamp(0, 9)),
                    &["9", "14", "0"],
                    "14 is above the top of the range, so you get the top: 9.",
                ),
                ask(
                    code!("let a: i32 = 3;
let b: i32 = 8;
(a - b).abs()" => {
                        let a: i32 = 3;
                        let b: i32 = 8;
                    } (a - b).abs()),
                    &["5", "-5", "11"],
                    "3 - 8 is -5, and `.abs()` drops the minus: 3 and 8 are 5 apart.",
                ),
                ask(
                    code!("let scores = vec![12, 40, 7];
scores.iter().max()" => {
                        let scores = vec![12, 40, 7];
                    } scores.iter().max()),
                    &["Some(40)", "40", "Some(7)"],
                    "40 is the biggest. It comes in a `Some`, because an empty list wouldn't have a biggest.",
                ),
                ask(
                    code!("let empty: Vec<i32> = Vec::new();
empty.iter().min()" => {
                        let empty: Vec<i32> = Vec::new();
                    } empty.iter().min()),
                    &["None", "Some(0)", PANICS],
                    "There's nothing in the list, so there's no smallest.",
                ),
            ],
            code: &[".min(", ".max(", ".clamp(", ".abs()"],
            signature: &[],
            hint: &[".min(", ".max(", ".clamp(", ".abs()"],
        },
        Lesson {
            id: "random",
            label: "Random numbers",
            title: "Random numbers: from 0 up to 1",
            group: "Numbers",
            before: &["as"],
            explain: &[
                "In these games, a function that needs chance gets a `random` number from outside: an `f64` that is at least 0 and always less than 1, such as 0.2531 or 0.9802. Some get `random` as a closure instead, and call `random()` for a new number each time.",
                "Multiply it by n and turn that into a whole number with `as usize`, which drops the decimals: `(random * 6.0) as usize` is 0, 1, 2, 3, 4 or 5.",
                "That way the checks can hand your function a number they choose, such as 0.5, and know what it should give.",
            ],
            example: code!("let random = 0.5;
(random * 10.0) as usize" => {
                let random = 0.5;
            } (random * 10.0) as usize),
            questions: vec![
                ask(
                    code!("let random = 0.25;
(random * 8.0) as usize" => {
                        let random = 0.25;
                    } (random * 8.0) as usize),
                    &["2", "0.25", "8"],
                    "0.25 × 8 is 2.0, and as a `usize` that's 2.",
                ),
                ask(
                    code!("let random = 0.99;
(random * 6.0) as usize" => {
                        let random = 0.99;
                    } (random * 6.0) as usize),
                    &["5", "6", "0"],
                    "0.99 × 6 is 5.94, and `as usize` drops the .94. You can never get 6.",
                ),
                ask(
                    code!("let random = 0.0;
(random * 6.0) as usize + 1" => {
                        let random = 0.0;
                    } (random * 6.0) as usize + 1),
                    &["1", "0", "6"],
                    "0 × 6 is 0, and adding 1 makes it a dice roll, from 1 to 6.",
                ),
                ask(
                    code!(r#"let items = vec!["rock", "paper", "scissors"];
let random = 0.7;
items[(random * items.len() as f64) as usize]"# => {
                        let items = vec!["rock", "paper", "scissors"];
                        let random = 0.7;
                    } items[(random * items.len() as f64) as usize]),
                    &[r#""scissors""#, r#""paper""#, PANICS],
                    "0.7 × 3 is 2.1, so the index is 2: the third item.",
                ),
                ask(
                    code!("let random = || 0.5;
(random() * 4.0) as usize" => {
                        let random = || 0.5;
                    } (random() * 4.0) as usize),
                    &["2", "0", "4"],
                    "Here `random` is a closure, and `random()` calls it: 0.5 × 4 is 2.",
                ),
            ],
            code: &["random"],
            signature: &["random"],
            hint: &["random() *", "random *", "* random"],
        },
        // Vectors
        Lesson {
            id: "index",
            label: "[index] and .len()",
            title: "Reading a Vec: [index] and .len()",
            group: "Vectors",
            before: &[],
            explain: &[
                "A `Vec` keeps values in order. `v[0]` is the first one, `v[1]` the second, and so on: counting starts at 0. The number in the brackets has to be a `usize`.",
                "`v.len()` is how many there are, so the last one is at `v.len() - 1`. `v.is_empty()` asks whether there are none.",
                "Reading past the end, such as `v[v.len()]`, panics: the program stops with an error.",
                "A grid is a Vec of Vecs. `grid[row]` is a whole row, and `grid[row][col]` one square in it.",
            ],
            example: code!(r#"let colors = vec!["red", "green", "blue"];
colors[0]"# => {
                let colors = vec!["red", "green", "blue"];
            } colors[0]),
            questions: vec![
                ask(
                    code!(r#"let colors = vec!["red", "green", "blue"];
colors[1]"# => {
                        let colors = vec!["red", "green", "blue"];
                    } colors[1]),
                    &[r#""green""#, r#""red""#, r#""blue""#],
                    "Counting starts at 0, so `[1]` is the second one.",
                ),
                ask(
                    code!(r#"let colors = vec!["red", "green", "blue"];
colors.len()"# => {
                        let colors = vec!["red", "green", "blue"];
                    } colors.len()),
                    &["3", "2", r#""blue""#],
                    "There are three colors. The last one is at 2, one less than the length.",
                ),
                ask(
                    code!(r#"let colors = vec!["red", "green", "blue"];
colors[3]"# => {
                        let colors = vec!["red", "green", "blue"];
                    } colors[3]),
                    &[PANICS, r#""blue""#, "None"],
                    "The last color is `colors[2]`. There's nothing at 3, and square brackets panic when there's nothing there.",
                ),
                ask(
                    code!("let grid = vec![vec![1, 2, 3], vec![4, 5, 6]];
grid[1][0]" => {
                        let grid = vec![vec![1, 2, 3], vec![4, 5, 6]];
                    } grid[1][0]),
                    &["4", "2", "[4, 5, 6]"],
                    "`grid[1]` is the second row, `[4, 5, 6]`, and `[0]` is its first number.",
                ),
                ask(
                    code!("let v = vec![5, 8, 2];
v[v.len() - 1]" => {
                        let v = vec![5, 8, 2];
                    } v[v.len() - 1]),
                    &["2", "5", PANICS],
                    "`v.len()` is 3, so `v.len() - 1` is 2: the last one.",
                ),
            ],
            code: &["#[", ".len()"],
            signature: &[],
            hint: &["#[", ".len()"],
        },
        Lesson {
            id: "vec",
            label: "vec!",
            title: "Making a Vec: vec! and Vec::new()",
            group: "Vectors",
            before: &[],
            explain: &[
                "`vec![1, 2, 3]` makes a Vec with those items in it. `Vec::new()` makes an empty one, to push items onto later.",
                "`vec![0; 4]` makes a Vec of four zeros: first the value, then a semicolon, then how many.",
                "For a grid, put one inside the other: `vec![vec![false; cols]; rows]` is `rows` rows, each of them `cols` squares wide.",
            ],
            example: code!("vec![0; 4]" => vec![0; 4]),
            questions: vec![
                ask(code!("vec!['x'; 3]" => vec!['x'; 3]), &["['x', 'x', 'x']", "['x', 3]", r#""xxx""#], "Three places, each holding an `'x'`."),
                ask(
                    code!("let grid = vec![vec![0; 3]; 2];
grid" => {
                        let grid = vec![vec![0; 3]; 2];
                    } grid),
                    &["[[0, 0, 0], [0, 0, 0]]", "[[0, 0], [0, 0], [0, 0]]", "[0, 0, 0, 0, 0, 0]"],
                    "The outer number, 2, is how many rows there are, and each row is three zeros.",
                ),
                ask(
                    code!("let grid = vec![vec![0; 3]; 2];
grid[0].len()" => {
                        let grid = vec![vec![0; 3]; 2];
                    } grid[0].len()),
                    &["3", "2", "6"],
                    "`grid[0]` is one row, three zeros long.",
                ),
                ask(
                    code!("let list: Vec<i32> = Vec::new();
list" => {
                        let list: Vec<i32> = Vec::new();
                    } list),
                    &["[]", "[0]", "None"],
                    "`Vec::new()` is empty: it has no items yet.",
                ),
                pick(
                    "[1, 1, 1]",
                    vec![code!("vec![1; 3]" => vec![1; 3]), code!("vec![3; 1]" => vec![3; 1]), code!("vec![1, 3]" => vec![1, 3])],
                    "The value comes first, then how many: three 1s. With a comma instead of the semicolon, it's just the two items.",
                ),
            ],
            code: &["vec![", "Vec::new()"],
            signature: &[],
            hint: &["vec![", "Vec::new()"],
        },
        Lesson {
            id: "push",
            label: "push and pop",
            title: "push and pop: add to the end, take from the end",
            group: "Vectors",
            before: &["mut"],
            explain: &[
                "`v.push(item)` puts an item at the end of the Vec. It changes that Vec, so the Vec needs `mut`.",
                "`v.pop()` takes the last item off and gives it to you, in a `Some`. On an empty Vec, it gives `None`.",
                "There's more: `v.remove(i)` takes out the item at position `i`, `v.extend(other)` adds all the items of `other` at the end, and `v.retain(|x| …)` keeps only the items the closure says `true` to.",
            ],
            example: code!("let mut stack = vec!['a', 'b'];
stack.push('c');
stack" => {
                let mut stack = vec!['a', 'b'];
                stack.push('c');
            } stack),
            questions: vec![
                ask(
                    code!("let mut path = vec![1, 2];
path.push(3);
path.push(4);
path" => {
                        let mut path = vec![1, 2];
                        path.push(3);
                        path.push(4);
                    } path),
                    &["[1, 2, 3, 4]", "[4, 3, 1, 2]", "[1, 2]"],
                    "Each `push` adds to the end, and `path` keeps the changes.",
                ),
                ask(
                    code!("let mut stack = vec!['a', 'b', 'c'];
stack.pop()" => {
                        let mut stack = vec!['a', 'b', 'c'];
                    } stack.pop()),
                    &["Some('c')", "'c'", "Some('a')"],
                    "`pop` gives you the last item, in a `Some`.",
                ),
                ask(
                    code!("let mut stack = vec!['a', 'b', 'c'];
stack.pop();
stack" => {
                        let mut stack = vec!['a', 'b', 'c'];
                        stack.pop();
                    } stack),
                    &["['a', 'b']", "['a', 'b', 'c']", "['b', 'c']"],
                    "The last item is gone from `stack` itself.",
                ),
                ask(
                    code!("let mut stack: Vec<i32> = Vec::new();
stack.pop()" => {
                        let mut stack: Vec<i32> = Vec::new();
                    } stack.pop()),
                    &["None", PANICS, "Some(0)"],
                    "There's nothing to take, so `pop` says `None`. It doesn't panic.",
                ),
                ask(
                    code!("let mut letters = vec!['a', 'b', 'c', 'd'];
letters.remove(1);
letters" => {
                        let mut letters = vec!['a', 'b', 'c', 'd'];
                        letters.remove(1);
                    } letters),
                    &["['a', 'c', 'd']", "['b', 'c', 'd']", "['a', 'b', 'd']"],
                    "Position 1 is the second item, `'b'`.",
                ),
            ],
            code: &[".push(", ".pop()", ".remove(", ".extend(", ".retain("],
            signature: &[],
            hint: &[".push(", ".pop()", ".remove(", ".extend(", ".retain("],
        },
        Lesson {
            id: "loops",
            label: "Loops",
            title: "Loops: for, ranges and while",
            group: "Vectors",
            before: &[],
            explain: &[
                "`for item in list { … }` runs the code in the braces once for every item in the list, with `item` set to each one in turn.",
                "`0..4` is a range: 0, 1, 2 and 3. It stops before 4. `0..=4` goes up to 4 and takes it too. So `for i in 0..v.len()` goes through every position of `v`.",
                "`(0..4).rev()` goes the other way: 3, 2, 1, 0. `for _ in 0..3` runs three times, when you don't need the number.",
                "`while test { … }` repeats as long as the test is true.",
            ],
            example: code!("let mut total = 0;
for n in [5, 10, 20] {
    total += n;
}
total" => {
                let mut total = 0;
                for n in [5, 10, 20] {
                    total += n;
                }
            } total),
            questions: vec![
                ask(
                    code!("let mut seen = Vec::new();
for i in 0..4 {
    seen.push(i);
}
seen" => {
                        let mut seen = Vec::new();
                        for i in 0..4 {
                            seen.push(i);
                        }
                    } seen),
                    &["[0, 1, 2, 3]", "[1, 2, 3, 4]", "[0, 1, 2, 3, 4]"],
                    "`0..4` starts at 0 and stops before 4.",
                ),
                ask(
                    code!("let mut total = 0;
for i in 1..=3 {
    total += i;
}
total" => {
                        let mut total = 0;
                        for i in 1..=3 {
                            total += i;
                        }
                    } total),
                    &["6", "3", "10"],
                    "`1..=3` takes the 3 too: 1 + 2 + 3 is 6.",
                ),
                ask(
                    code!(r#"let mut count = 0;
for word in ["hi", "yo", "hey"] {
    if word.len() == 2 {
        count += 1;
    }
}
count"# => {
                        let mut count = 0;
                        for word in ["hi", "yo", "hey"] {
                            if word.len() == 2 {
                                count += 1;
                            }
                        }
                    } count),
                    &["2", "3", "1"],
                    "`hi` and `yo` have two letters, `hey` has three.",
                ),
                ask(
                    code!("let mut n = 1;
while n < 20 {
    n *= 2;
}
n" => {
                        let mut n = 1;
                        while n < 20 {
                            n *= 2;
                        }
                    } n),
                    &["32", "16", "20"],
                    "`n` doubles: 2, 4, 8, 16, 32. At 32 the test `n < 20` is false, so the loop stops.",
                ),
                ask(
                    code!("let mut seen = Vec::new();
for i in (1..4).rev() {
    seen.push(i);
}
seen" => {
                        let mut seen = Vec::new();
                        for i in (1..4).rev() {
                            seen.push(i);
                        }
                    } seen),
                    &["[3, 2, 1]", "[4, 3, 2, 1]", "[1, 2, 3]"],
                    "`1..4` is 1, 2 and 3, and `.rev()` turns it round.",
                ),
            ],
            code: &["for ", "while "],
            signature: &[],
            hint: &["for # in", "for (", "for &", "while "],
        },
        Lesson {
            id: "slices",
            label: "Slices",
            title: "Slices: part of a Vec",
            group: "Vectors",
            before: &["index"],
            explain: &[
                "`&v[1..3]` is a slice: a look at part of `v`, from position 1 up to, but not including, 3. Nothing is copied.",
                "Leave out a number to go all the way: `&v[2..]` is everything from position 2 on, and `&v[..2]` is the first two.",
                "A function that takes `&[Tile]` takes a slice. It reads it like a Vec, with `[i]`, `.len()` and `.iter()`. Hand it `&v` for a whole Vec.",
            ],
            example: code!("let v = vec![10, 20, 30, 40];
&v[1..3]" => {
                let v = vec![10, 20, 30, 40];
            } &v[1..3]),
            questions: vec![
                ask(
                    code!("let v = vec![10, 20, 30, 40];
&v[2..]" => {
                        let v = vec![10, 20, 30, 40];
                    } &v[2..]),
                    &["[30, 40]", "[10, 20]", "[20, 30, 40]"],
                    "From position 2 to the end. Position 2 is the third item: 30.",
                ),
                ask(
                    code!("let v = vec![10, 20, 30, 40];
&v[..1]" => {
                        let v = vec![10, 20, 30, 40];
                    } &v[..1]),
                    &["[10]", "10", "[10, 20]"],
                    "Up to, but not including, 1: just the first item, still in a slice.",
                ),
                ask(
                    code!("let v = vec![10, 20, 30, 40];
v[1..].len()" => {
                        let v = vec![10, 20, 30, 40];
                    } v[1..].len()),
                    &["3", "4", "1"],
                    "Everything but the first one: three items.",
                ),
                ask(
                    code!("fn total(numbers: &[i32]) -> i32 {
    let mut sum = 0;
    for n in numbers {
        sum += n;
    }
    sum
}
let v = vec![1, 2, 3, 4];
total(&v[..2])" => {
                        fn total(numbers: &[i32]) -> i32 {
                            let mut sum = 0;
                            for n in numbers {
                                sum += n;
                            }
                            sum
                        }
                        let v = vec![1, 2, 3, 4];
                    } total(&v[..2])),
                    &["3", "10", "7"],
                    "The function only sees the slice, the first two numbers: 1 + 2 is 3.",
                ),
                ask(
                    code!("let v = vec![10, 20, 30];
&v[1..5]" => {
                        let v = vec![10, 20, 30];
                    } &v[1..5]),
                    &[PANICS, "[20, 30]", "[]"],
                    "`v` ends at position 2. A slice that goes past the end panics, just like `v[5]` does.",
                ),
            ],
            code: &["[..", "..]", "[#..#]", "[#..=#]"],
            signature: &[],
            hint: &["[..", "..]", "[#..#]"],
        },
        Lesson {
            id: "contains",
            label: ".contains()",
            title: ".contains(): is it in there?",
            group: "Vectors",
            before: &[],
            explain: &[
                "`v.contains(&x)` gives `true` when `x` is in `v`. The `&` is there because `contains` only needs to look at `x`.",
                "It compares with `==`, so it works for structs that can be compared too: `cells.contains(&Cell { col: 1, row: 2 })` is true when one of the cells has that col and row.",
                "Ranges have it too: `(0..8).contains(&col)` asks whether `col` is from 0 to 7.",
            ],
            example: code!(r#"let fruit = vec!["apple", "pear"];
fruit.contains(&"pear")"# => {
                let fruit = vec!["apple", "pear"];
            } fruit.contains(&"pear")),
            questions: vec![
                ask(
                    code!(r#"let colors = vec!["red", "blue"];
colors.contains(&"green")"# => {
                        let colors = vec!["red", "blue"];
                    } colors.contains(&"green")),
                    &["false", "true", "None"],
                    "There's no green in the Vec.",
                ),
                ask(
                    code!("let cells = vec![Cell { col: 1, row: 2 }];
cells.contains(&Cell { col: 1, row: 2 })" => {
                        let cells = vec![Cell { col: 1, row: 2 }];
                    } cells.contains(&Cell { col: 1, row: 2 })),
                    &["true", "false", PANICS],
                    "The two cells are equal: the same col and the same row. That's all `contains` asks.",
                ),
                ask(
                    code!("let col = 8;
(0..8).contains(&col)" => {
                        let col = 8;
                    } (0..8).contains(&col)),
                    &["false", "true", "8"],
                    "`0..8` stops before 8.",
                ),
                ask(
                    code!(r#"let word = "hello";
word.contains('l')"# => {
                        let word = "hello";
                    } word.contains('l')),
                    &["true", "false", "2"],
                    "Text has `contains` too. It takes the letter itself, without a `&`.",
                ),
            ],
            code: &[".contains("],
            signature: &[],
            hint: &[".contains("],
        },
        // Iterators
        Lesson {
            id: "map",
            label: ".map()",
            title: ".iter(), .map() and .collect(): change every item",
            group: "Iterators",
            before: &["closures"],
            explain: &[
                "`v.iter()` goes through the items of `v` one at a time. On its own it doesn't do anything yet: you add steps after it.",
                "`.map(|x| …)` changes every item: the closure gets each one and gives back something new. `.collect()` then puts the results in a new Vec. The old one stays as it was.",
                "Rust needs to know what to collect into. Say it where the Vec goes, `let doubled: Vec<i32> = …`, or at the end: `.collect::<Vec<i32>>()`.",
                "`.iter()` hands out each item as a reference, `&x`: a way to look at it without taking it. Sums like `n * 2` work on it as it is. To compare it, write `*n` for the number itself.",
            ],
            example: code!("let prices = vec![3, 5, 8];
let doubled: Vec<i32> = prices.iter().map(|p| p * 2).collect();
doubled" => {
                let prices = vec![3, 5, 8];
                let doubled: Vec<i32> = prices.iter().map(|p| p * 2).collect();
            } doubled),
            questions: vec![
                ask(
                    code!("let numbers = vec![1, 2, 3];
let bigger: Vec<i32> = numbers.iter().map(|n| n + 10).collect();
bigger" => {
                        let numbers = vec![1, 2, 3];
                        let bigger: Vec<i32> = numbers.iter().map(|n| n + 10).collect();
                    } bigger),
                    &["[11, 12, 13]", "[1, 2, 3, 10]", "36"],
                    "Every number gets 10 added, and `collect` puts the answers in a new Vec.",
                ),
                ask(
                    code!(r#"let words = vec!["cat", "horse"];
let lengths: Vec<usize> = words.iter().map(|w| w.len()).collect();
lengths"# => {
                        let words = vec!["cat", "horse"];
                        let lengths: Vec<usize> = words.iter().map(|w| w.len()).collect();
                    } lengths),
                    &["[3, 5]", "2", r#"["cat", "horse"]"#],
                    "Each word turns into its length. Two words in, two numbers out.",
                ),
                ask(
                    code!("let numbers = vec![4, 7, 1];
let big: Vec<bool> = numbers.iter().map(|n| *n > 3).collect();
big" => {
                        let numbers = vec![4, 7, 1];
                        let big: Vec<bool> = numbers.iter().map(|n| *n > 3).collect();
                    } big),
                    &["[true, true, false]", "[4, 7]", "true"],
                    "`map` keeps every place and puts the closure's answer there, here true or false. To keep only some items, use `.filter()`.",
                ),
                ask(
                    code!("let numbers = vec![1, 2];
let bigger: Vec<i32> = numbers.iter().map(|n| n * 100).collect();
numbers" => {
                        let numbers = vec![1, 2];
                        let bigger: Vec<i32> = numbers.iter().map(|n| n * 100).collect();
                    } numbers),
                    &["[1, 2]", "[100, 200]", "[]"],
                    "`map` makes a new Vec, `bigger`, and leaves the old one alone.",
                ),
                pick(
                    "[0, 1, 2]",
                    vec![
                        code!("(0..3).collect::<Vec<i32>>()" => (0..3).collect::<Vec<i32>>()),
                        code!("(1..3).collect::<Vec<i32>>()" => (1..3).collect::<Vec<i32>>()),
                        code!("(0..=3).collect::<Vec<i32>>()" => (0..=3).collect::<Vec<i32>>()),
                    ],
                    "A range can be collected too: `0..3` is 0, 1 and 2.",
                ),
            ],
            code: &[".map(", ".collect"],
            signature: &[],
            hint: &[".map(", ".collect"],
        },
        Lesson {
            id: "filter",
            label: ".filter()",
            title: ".filter(): keep some items",
            group: "Iterators",
            before: &["map"],
            explain: &[
                "`.filter(|x| test)` keeps only the items for which the test is `true`. The others are left out, and the ones that stay keep their order.",
                "`filter` only looks at the items, so the closure gets a reference to each one. After `.into_iter()`, which hands out the items themselves, write `*n` for the number: `|n| *n > 10`.",
                "After `.iter()`, which hands out references already, the closure gets a reference to a reference. Then `|&&n| n > 10` unpacks both.",
            ],
            example: code!("let ages = vec![4, 12, 7, 15];
let older: Vec<i32> = ages.into_iter().filter(|age| *age > 10).collect();
older" => {
                let ages = vec![4, 12, 7, 15];
                let older: Vec<i32> = ages.into_iter().filter(|age| *age > 10).collect();
            } older),
            questions: vec![
                ask(
                    code!("let numbers = vec![5, 2, 8, 1];
let small: Vec<i32> = numbers.into_iter().filter(|n| *n < 5).collect();
small" => {
                        let numbers = vec![5, 2, 8, 1];
                        let small: Vec<i32> = numbers.into_iter().filter(|n| *n < 5).collect();
                    } small),
                    &["[2, 1]", "[5, 8]", "[1, 2]"],
                    "2 and 1 are less than 5, and they stay in the order they were in.",
                ),
                ask(
                    code!("let numbers = vec![1, 2, 3];
let big: Vec<i32> = numbers.into_iter().filter(|n| *n > 10).collect();
big" => {
                        let numbers = vec![1, 2, 3];
                        let big: Vec<i32> = numbers.into_iter().filter(|n| *n > 10).collect();
                    } big),
                    &["[]", "None", "[1, 2, 3]"],
                    "No number passes the test, so the new Vec is empty.",
                ),
                ask(
                    code!("let letters = vec!['a', 'b', 'c'];
let kept: Vec<char> = letters.into_iter().filter(|x| *x != 'b').collect();
kept" => {
                        let letters = vec!['a', 'b', 'c'];
                        let kept: Vec<char> = letters.into_iter().filter(|x| *x != 'b').collect();
                    } kept),
                    &["['a', 'c']", "['b']", "['a', 'b', 'c']"],
                    "Everything that isn't `'b'` stays: that's how to take something out.",
                ),
                ask(
                    code!("let lights = vec![true, false, true, true];
lights.iter().filter(|&&on| on).count()" => {
                        let lights = vec![true, false, true, true];
                    } lights.iter().filter(|&&on| on).count()),
                    &["3", "4", "1"],
                    "`filter` keeps the three lights that are on, and `count` counts them. `|&&on|` unpacks the two references, so `on` is just true or false.",
                ),
                pick(
                    "[2, 4]",
                    vec![
                        code!("vec![1, 2, 3, 4].into_iter().filter(|n| n % 2 == 0).collect::<Vec<i32>>()" => vec![1, 2, 3, 4].into_iter().filter(|n| n % 2 == 0).collect::<Vec<i32>>()),
                        code!("vec![1, 2, 3, 4].into_iter().map(|n| n * 2).collect::<Vec<i32>>()" => vec![1, 2, 3, 4].into_iter().map(|n| n * 2).collect::<Vec<i32>>()),
                        code!("vec![1, 2, 3, 4].into_iter().filter(|n| *n > 1).collect::<Vec<i32>>()" => vec![1, 2, 3, 4].into_iter().filter(|n| *n > 1).collect::<Vec<i32>>()),
                    ],
                    "The even numbers are the ones with nothing left over after dividing by 2. `map` would keep all four places.",
                ),
            ],
            code: &[".filter("],
            signature: &[],
            hint: &[".filter("],
        },
        Lesson {
            id: "any-all",
            label: ".any() and .all()",
            title: ".any() and .all(): ask about all the items",
            group: "Iterators",
            before: &["closures"],
            explain: &[
                "`.any(|x| test)` gives `true` if the test is true for at least one item.",
                "`.all(|x| test)` gives `true` only if the test is true for every single item.",
                "Both stop as soon as they know the answer. On an empty list, `any` is `false` and `all` is `true`, because no item fails the test.",
                "After `.iter()`, the closure gets a reference to each item: write `*n` for the number itself.",
            ],
            example: code!("let lights = vec![false, true, false];
lights.iter().any(|on| *on)" => {
                let lights = vec![false, true, false];
            } lights.iter().any(|on| *on)),
            questions: vec![
                ask(
                    code!("let scores = vec![3, 9, 4];
scores.iter().any(|s| *s > 8)" => {
                        let scores = vec![3, 9, 4];
                    } scores.iter().any(|s| *s > 8)),
                    &["true", "false", "9"],
                    "9 is more than 8, and one is enough for `any`.",
                ),
                ask(
                    code!("let scores = vec![3, 9, 4];
scores.iter().all(|s| *s > 3)" => {
                        let scores = vec![3, 9, 4];
                    } scores.iter().all(|s| *s > 3)),
                    &["false", "true", "[9, 4]"],
                    "3 is not more than 3, so not every score passes.",
                ),
                ask(
                    code!("let lights = vec![false, false];
lights.iter().all(|on| !on)" => {
                        let lights = vec![false, false];
                    } lights.iter().all(|on| !on)),
                    &["true", "false", "[true, true]"],
                    "`!on` means “not on”. Every light is off.",
                ),
                ask(
                    code!("let empty: Vec<i32> = Vec::new();
empty.iter().all(|n| *n > 100)" => {
                        let empty: Vec<i32> = Vec::new();
                    } empty.iter().all(|n| *n > 100)),
                    &["true", "false", "None"],
                    "No item fails the test, so `all` is true. Check for an empty list yourself when that matters.",
                ),
            ],
            code: &[".any(", ".all("],
            signature: &[],
            hint: &[".any(", ".all("],
        },
        Lesson {
            id: "count-sum",
            label: ".count() and .sum()",
            title: ".count() and .sum(): count and add up",
            group: "Iterators",
            before: &["closures"],
            explain: &[
                "`.count()` counts the items. It's handy after `.filter()`: `v.iter().filter(|x| …).count()` counts the items that pass a test.",
                "`.sum()` adds them all up. Rust needs to know what kind of number the total is: `let total: i32 = v.iter().sum();`",
                "An empty list counts 0 and adds up to 0.",
            ],
            example: code!("let dice = vec![3, 5, 6];
let total: i32 = dice.iter().sum();
total" => {
                let dice = vec![3, 5, 6];
                let total: i32 = dice.iter().sum();
            } total),
            questions: vec![
                ask(
                    code!(r#"let words = vec!["hi", "yo", "hey"];
words.iter().filter(|w| w.len() == 2).count()"# => {
                        let words = vec!["hi", "yo", "hey"];
                    } words.iter().filter(|w| w.len() == 2).count()),
                    &["2", "3", "1"],
                    "`hi` and `yo` have two letters, `hey` has three.",
                ),
                ask(
                    code!("let numbers = vec![4, 1, 5];
let total: i32 = numbers.iter().sum();
total" => {
                        let numbers = vec![4, 1, 5];
                        let total: i32 = numbers.iter().sum();
                    } total),
                    &["10", "3", "[4, 1, 5]"],
                    "4 + 1 + 5 is 10.",
                ),
                ask(
                    code!("let board = vec![vec![1, 2], vec![3]];
let tiles: usize = board.iter().map(|row| row.len()).sum();
tiles" => {
                        let board = vec![vec![1, 2], vec![3]];
                        let tiles: usize = board.iter().map(|row| row.len()).sum();
                    } tiles),
                    &["3", "2", "6"],
                    "Each row turns into its length, 2 and 1, and `sum` adds those up.",
                ),
                ask(
                    code!("let empty: Vec<i32> = Vec::new();
let total: i32 = empty.iter().sum();
total" => {
                        let empty: Vec<i32> = Vec::new();
                        let total: i32 = empty.iter().sum();
                    } total),
                    &["0", "None", PANICS],
                    "There's nothing to add up, so the total is 0.",
                ),
                ask(
                    code!("(0..10).filter(|n| n % 3 == 0).count()" => (0..10).filter(|n| n % 3 == 0).count()),
                    &["4", "3", "10"],
                    "0, 3, 6 and 9 divide by 3 with nothing left over. Don't forget the 0!",
                ),
            ],
            code: &[".count()", ".sum"],
            signature: &[],
            hint: &[".count()", ".sum"],
        },
        Lesson {
            id: "enumerate",
            label: ".enumerate() and .zip()",
            title: ".enumerate() and .zip(): two things at a time",
            group: "Iterators",
            before: &["loops"],
            explain: &[
                "`.enumerate()` hands out each item together with its position, as a pair: `(index, item)`. `for (i, x) in v.iter().enumerate()` gives you both in a loop.",
                "`.zip(other)` pairs up the items of two lists, first with first and second with second. It stops at the end of the shorter one.",
                "A pair like `(1, 'b')` is a tuple. `let (n, letter) = pair;` takes it apart.",
            ],
            example: code!("let letters = vec!['a', 'b', 'c'];
let pairs: Vec<(usize, char)> = letters.into_iter().enumerate().collect();
pairs" => {
                let letters = vec!['a', 'b', 'c'];
                let pairs: Vec<(usize, char)> = letters.into_iter().enumerate().collect();
            } pairs),
            questions: vec![
                ask(
                    code!("let letters = vec!['x', 'y', 'z'];
let mut found = 0;
for (i, letter) in letters.iter().enumerate() {
    if *letter == 'z' {
        found = i;
    }
}
found" => {
                        let letters = vec!['x', 'y', 'z'];
                        let mut found = 0;
                        for (i, letter) in letters.iter().enumerate() {
                            if *letter == 'z' {
                                found = i;
                            }
                        }
                    } found),
                    &["2", "3", "'z'"],
                    "The positions start at 0: x is at 0, y at 1 and z at 2.",
                ),
                ask(
                    code!(r#"let names = vec!["Ann", "Bo"];
let pairs: Vec<(usize, &str)> = names.into_iter().enumerate().collect();
pairs"# => {
                        let names = vec!["Ann", "Bo"];
                        let pairs: Vec<(usize, &str)> = names.into_iter().enumerate().collect();
                    } pairs),
                    &[r#"[(0, "Ann"), (1, "Bo")]"#, r#"[(1, "Ann"), (2, "Bo")]"#, r#"["Ann", "Bo"]"#],
                    "Each name comes with its position, starting at 0.",
                ),
                ask(
                    code!("let code = vec![1, 2, 3];
let guess = vec![1, 5, 3];
code.iter().zip(&guess).filter(|(a, b)| a == b).count()" => {
                        let code = vec![1, 2, 3];
                        let guess = vec![1, 5, 3];
                    } code.iter().zip(&guess).filter(|(a, b)| a == b).count()),
                    &["2", "1", "3"],
                    "`zip` pairs them up: (1, 1), (2, 5) and (3, 3). Two of the pairs match.",
                ),
                ask(
                    code!("let a = vec![1, 2, 3];
let b = vec![10, 20];
let pairs: Vec<(i32, i32)> = a.into_iter().zip(b).collect();
pairs" => {
                        let a = vec![1, 2, 3];
                        let b = vec![10, 20];
                        let pairs: Vec<(i32, i32)> = a.into_iter().zip(b).collect();
                    } pairs),
                    &["[(1, 10), (2, 20)]", "[(1, 10), (2, 20), (3, 0)]", "[1, 10, 2, 20]"],
                    "`zip` stops when the shorter list runs out, so the 3 has no partner and is left out.",
                ),
                ask(
                    code!("let pair = (3, 'b');
let (n, letter) = pair;
letter" => {
                        let pair = (3, 'b');
                        let (n, letter) = pair;
                    } letter),
                    &["'b'", "3", "(3, 'b')"],
                    "`let (n, letter) = pair;` takes the pair apart: `n` is 3 and `letter` is `'b'`.",
                ),
            ],
            code: &[".enumerate()", ".zip("],
            signature: &[],
            hint: &[".enumerate()", ".zip("],
        },
        Lesson {
            id: "find",
            label: ".find()",
            title: ".find() and .position(): the first one that fits",
            group: "Iterators",
            before: &["closures", "option"],
            explain: &[
                "`.find(|x| test)` gives the first item for which the test is true, as `Some(item)`, or `None` if there is none.",
                "`.position(|x| test)` gives that item's position instead: `Some(index)` or `None`.",
                "Both stop at the first match. To get all the matches, use `.filter()`.",
            ],
            example: code!("let ages = vec![4, 12, 7, 15];
ages.into_iter().find(|age| *age > 10)" => {
                let ages = vec![4, 12, 7, 15];
            } ages.into_iter().find(|age| *age > 10)),
            questions: vec![
                ask(
                    code!("let numbers = vec![3, 8, 10];
numbers.into_iter().find(|n| *n > 5)" => {
                        let numbers = vec![3, 8, 10];
                    } numbers.into_iter().find(|n| *n > 5)),
                    &["Some(8)", "[8, 10]", "Some(10)"],
                    "`find` stops at the first match. `filter` would give you all of them.",
                ),
                ask(
                    code!("let numbers = vec![3, 8, 10];
numbers.into_iter().find(|n| *n > 50)" => {
                        let numbers = vec![3, 8, 10];
                    } numbers.into_iter().find(|n| *n > 50)),
                    &["None", "Some(0)", "[]"],
                    "Nothing matches, so there's nothing to give back.",
                ),
                ask(
                    code!("let numbers = vec![3, 8, 10];
numbers.iter().position(|n| *n > 5)" => {
                        let numbers = vec![3, 8, 10];
                    } numbers.iter().position(|n| *n > 5)),
                    &["Some(1)", "Some(8)", "Some(2)"],
                    "8 is the first match, and it's at position 1.",
                ),
                ask(
                    code!("let rows = vec![Some('x'), None, None];
(0..3).rev().find(|row| rows[*row].is_none())" => {
                        let rows = vec![Some('x'), None, None];
                    } (0..3).rev().find(|row| rows[*row].is_none())),
                    &["Some(2)", "Some(1)", "None"],
                    "`.rev()` starts with 2, the last row, and that one is empty already.",
                ),
            ],
            code: &[".find(", ".position("],
            signature: &[],
            hint: &[".find(", ".position("],
        },
        Lesson {
            id: "flatten",
            label: ".flatten()",
            title: ".flatten(): one list from a list of lists",
            group: "Iterators",
            before: &["count-sum"],
            explain: &[
                "`grid.iter().flatten()` goes through every square of a grid, row after row, as if it were one long list.",
                "That's handy with what comes after it: `.count()`, `.filter()`, `.all()` and the others then work on every square at once.",
                "On a list of Options, `.flatten()` skips the `None`s and takes the values out of the `Some`s.",
            ],
            example: code!("let grid = vec![vec![1, 2], vec![3, 4]];
let all: Vec<i32> = grid.into_iter().flatten().collect();
all" => {
                let grid = vec![vec![1, 2], vec![3, 4]];
                let all: Vec<i32> = grid.into_iter().flatten().collect();
            } all),
            questions: vec![
                ask(
                    code!("let grid = vec![vec!['a', 'b'], vec!['c']];
let all: Vec<char> = grid.into_iter().flatten().collect();
all" => {
                        let grid = vec![vec!['a', 'b'], vec!['c']];
                        let all: Vec<char> = grid.into_iter().flatten().collect();
                    } all),
                    &["['a', 'b', 'c']", "[['a', 'b'], ['c']]", "2"],
                    "All the letters end up in one list, in order.",
                ),
                ask(
                    code!("let grid = vec![vec![1, 0], vec![0, 1], vec![1, 1]];
grid.iter().flatten().count()" => {
                        let grid = vec![vec![1, 0], vec![0, 1], vec![1, 1]];
                    } grid.iter().flatten().count()),
                    &["6", "3", "2"],
                    "Three rows of two: six squares.",
                ),
                ask(
                    code!("let lights = vec![vec![true, false], vec![false, true]];
lights.iter().flatten().filter(|&&on| on).count()" => {
                        let lights = vec![vec![true, false], vec![false, true]];
                    } lights.iter().flatten().filter(|&&on| on).count()),
                    &["2", "4", "1"],
                    "`flatten` gives the four lights, and `filter` keeps the two that are on.",
                ),
                ask(
                    code!("let found = vec![Some(3), None, Some(5)];
let values: Vec<i32> = found.into_iter().flatten().collect();
values" => {
                        let found = vec![Some(3), None, Some(5)];
                        let values: Vec<i32> = found.into_iter().flatten().collect();
                    } values),
                    &["[3, 5]", "[3, 0, 5]", "[Some(3), Some(5)]"],
                    "On Options, `flatten` skips the `None` and takes the numbers out of the `Some`s.",
                ),
            ],
            code: &[".flatten()", ".flat_map("],
            signature: &[],
            hint: &[".flatten()", ".flat_map("],
        },
        // Structs and text
        Lesson {
            id: "structs",
            label: "Structs",
            title: "Structs: values with names",
            group: "Structs and text",
            before: &[],
            explain: &[
                "A struct keeps values under names. Many of the games have one like this: `struct Cell { col: i32, row: i32 }`. `Cell { col: 2, row: 5 }` makes one, and if it's called `cell`, then `cell.row` is 5.",
                "When a variable has the same name as the field, you can write it once: `Cell { col, row }` means `Cell { col: col, row: row }`.",
                "`Cell { col: 3, ..cell }` makes a copy of `cell` with another `col`: the two dots fill in everything else from `cell`.",
                "`let Cell { col, row } = cell;` takes the fields out, into two variables at once. And when the struct has `#[derive(PartialEq)]` above it, `==` compares the fields.",
            ],
            example: code!("let cell = Cell { col: 2, row: 5 };
cell.row" => {
                let cell = Cell { col: 2, row: 5 };
            } cell.row),
            questions: vec![
                ask(
                    code!("let cell = Cell { col: 2, row: 5 };
Cell { col: cell.col + 1, ..cell }" => {
                        let cell = Cell { col: 2, row: 5 };
                    } Cell { col: cell.col + 1, ..cell }),
                    &["Cell { col: 3, row: 5 }", "Cell { col: 3, row: 6 }", "Cell { col: 2, row: 5 }"],
                    "`..cell` copies `row` from `cell`, and `col` is the new one.",
                ),
                ask(
                    code!("let col = 3;
let row = 1;
Cell { col, row }" => {
                        let col = 3;
                        let row = 1;
                    } Cell { col, row }),
                    &["Cell { col: 3, row: 1 }", "(3, 1)", "Cell { col: 1, row: 3 }"],
                    "`Cell { col, row }` is short for `Cell { col: col, row: row }`.",
                ),
                ask(
                    code!("let a = Cell { col: 1, row: 1 };
let b = Cell { col: 1, row: 1 };
a == b" => {
                        let a = Cell { col: 1, row: 1 };
                        let b = Cell { col: 1, row: 1 };
                    } a == b),
                    &["true", "false", PANICS],
                    "Cells can be compared, and these two have the same fields, so they're equal.",
                ),
                ask(
                    code!("let cell = Cell { col: 4, row: 7 };
let Cell { col, row } = cell;
col + row" => {
                        let cell = Cell { col: 4, row: 7 };
                        let Cell { col, row } = cell;
                    } col + row),
                    &["11", "47", "Cell { col: 4, row: 7 }"],
                    "`let Cell { col, row } = cell;` makes two variables, `col` and `row`, from the fields: 4 + 7 is 11.",
                ),
                pick(
                    "Cell { col: 0, row: 2 }",
                    vec![
                        code!("Cell { row: 2, col: 0 }" => Cell { row: 2, col: 0 }),
                        code!("Cell { col: 2, row: 0 }" => Cell { col: 2, row: 0 }),
                        code!("Cell { col: 0, row: 1 }" => Cell { col: 0, row: 1 }),
                    ],
                    "The fields can come in any order: their names say which is which.",
                ),
            ],
            code: &["# { #: ", ", ..", "{ ..", "let # { "],
            signature: &[],
            hint: &["# { #: ", ", ..", "{ ..", "let # { "],
        },
        Lesson {
            id: "copies",
            label: "Copies",
            title: "Copies: .clone(), Copy and .copied()",
            group: "Structs and text",
            before: &["mut"],
            explain: &[
                "Small values, such as numbers, `bool`s and a `Cell`, are copied when you hand them on: after `let b = a;`, `b` has its own copy, and you can still use `a`. Types like that are `Copy`.",
                "A `Vec` or a `String` isn't copied by itself: `let b = a;` moves it, and then `a` can't be used any more. `a.clone()` makes a whole new copy, which you may change without changing the first one.",
                "`.iter()` hands out references to the items. `.copied()` turns them into copies, for a `Vec<i32>` rather than one of references. `.to_vec()` copies a whole slice into a new Vec.",
            ],
            example: code!("let a = vec![1, 2];
let mut b = a.clone();
b.push(3);
a" => {
                let a = vec![1, 2];
                let mut b = a.clone();
                b.push(3);
            } a),
            questions: vec![
                ask(
                    code!("let a = vec![1, 2];
let mut b = a.clone();
b.push(3);
b" => {
                        let a = vec![1, 2];
                        let mut b = a.clone();
                        b.push(3);
                    } b),
                    &["[1, 2, 3]", "[1, 2]", "[3]"],
                    "`b` is a copy, and the 3 went onto the copy.",
                ),
                ask(
                    code!("let x = 5;
let mut y = x;
y += 1;
x" => {
                        let x = 5;
                        let mut y = x;
                        y += 1;
                    } x),
                    &["5", "6", "11"],
                    "`y` got its own copy of 5. Changing `y` leaves `x` alone.",
                ),
                ask(
                    code!("let mut board = vec![vec![0, 0]];
let before = board.clone();
board[0][0] = 9;
before" => {
                        let mut board = vec![vec![0, 0]];
                        let before = board.clone();
                        board[0][0] = 9;
                    } before),
                    &["[[0, 0]]", "[[9, 0]]", "[]"],
                    "`before` is a whole copy, made before the change, so it still has the 0.",
                ),
                ask(
                    code!("let row = [1, 2, 3];
let mut copy = row.to_vec();
copy.push(4);
(row.len(), copy.len())" => {
                        let row = [1, 2, 3];
                        let mut copy = row.to_vec();
                        copy.push(4);
                    } (row.len(), copy.len())),
                    &["(3, 4)", "(4, 4)", "(3, 3)"],
                    "`to_vec` makes a new Vec. The new one grows, and `row` stays three long.",
                ),
            ],
            code: &[".clone()", ".copied()", ".cloned()", ".to_vec()"],
            signature: &[],
            hint: &[".clone()", ".copied()", ".cloned()", ".to_vec()"],
        },
        Lesson {
            id: "text",
            label: "Text",
            title: "Text: String, format! and .chars()",
            group: "Structs and text",
            before: &[],
            explain: &[
                "Text in double quotes, such as `\"hello\"`, is a `&str`: text you can read. A `String` is text you own and may change, such as one made by `format!` or `String::from(\"hi\")`.",
                "`format!` fills in values: `format!(\"{} has {} points\", name, score)` puts `name` at the first `{}` and `score` at the second. You can write a variable's name in the braces too: `format!(\"{name}!\")`. `{:02}` writes a number with at least two digits.",
                "`text.len()` is how long it is: for plain letters, how many there are. `text.chars()` goes through the letters one at a time. A single letter is a `char`, in single quotes: `'a'`.",
            ],
            example: code!(r#"let name = "Sam";
let score = 7;
format!("{name} has {score} points")"# => {
                let name = "Sam";
                let score = 7;
            } format!("{name} has {score} points")),
            questions: vec![
                ask(
                    code!(r#"format!("{}:{:02}", 3, 7)"# => format!("{}:{:02}", 3, 7)),
                    &[r#""3:07""#, r#""3:7""#, r#""37""#],
                    "`{:02}` writes the 7 with two digits, with a 0 in front.",
                ),
                ask(
                    code!(r#"let word = "hello";
word.len()"# => {
                        let word = "hello";
                    } word.len()),
                    &["5", "4", "'o'"],
                    "h, e, l, l, o: five letters.",
                ),
                ask(
                    code!(r#"let word = "cat";
let letters: Vec<char> = word.chars().collect();
letters"# => {
                        let word = "cat";
                        let letters: Vec<char> = word.chars().collect();
                    } letters),
                    &["['c', 'a', 't']", r#"["cat"]"#, r#""c a t""#],
                    "`chars` goes through the letters one at a time, and `collect` puts them in a Vec. Each one is a `char`, in single quotes.",
                ),
                ask(
                    code!(r#"let mut word = String::from("cat");
word.push('s');
word"# => {
                        let mut word = String::from("cat");
                        word.push('s');
                    } word),
                    &[r#""cats""#, r#""scat""#, r#""cat""#],
                    "`push` adds one letter at the end of a String.",
                ),
                ask(
                    code!(r#"let word = "rust";
word.to_uppercase()"# => {
                        let word = "rust";
                    } word.to_uppercase()),
                    &[r#""RUST""#, r#""Rust""#, r#""rust""#],
                    "Every letter becomes a capital.",
                ),
            ],
            code: &["format!(", ".chars()", "String", ".to_string()"],
            signature: &["String", "&str", "char"],
            hint: &["format!(", ".chars()", "String"],
        },
    ]
}
