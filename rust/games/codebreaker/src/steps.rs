//! The steps of Code Breaker, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{describe_codes, describe_history, in_colors};
use crate::model::{Answer, Code, Turn};

/// A random that gives these numbers, one after the other, again and again.
fn numbers(values: &'static [f64]) -> impl FnMut() -> f64 {
    let mut next = 0;
    move || {
        let value = values[next % values.len()];
        next += 1;
        value
    }
}

fn some_codes() -> Vec<Code> {
    vec![vec![0, 0, 1, 1], vec![0, 1, 2, 3], vec![1, 1, 0, 0], vec![2, 2, 2, 2], vec![0, 0, 0, 0], vec![3, 2, 1, 0]]
}

fn turn(guess: Code, right_place: usize, wrong_place: usize) -> Turn {
    Turn { guess, answer: Answer { right_place, wrong_place } }
}

fn two_reds() -> Vec<Turn> {
    vec![turn(vec![0, 0, 0, 0], 2, 0)]
}

fn then_swapped() -> Vec<Turn> {
    vec![turn(vec![0, 0, 0, 0], 2, 0), turn(vec![1, 1, 0, 0], 0, 4)]
}

fn all_wrong_place() -> Vec<Turn> {
    vec![turn(vec![0, 1, 2, 3], 0, 4)]
}

fn add_peg(rules: Rules) -> Vec<Check> {
    vec![
        check("add_peg(vec![], 2)", move || (rules.add_peg)(vec![], 2), "[2]"),
        check("add_peg(vec![0, 1], 5)", move || (rules.add_peg)(vec![0, 1], 5), "[0, 1, 5]"),
        check("add_peg(vec![0, 1, 2, 3], 4), where the guess is full", move || (rules.add_peg)(vec![0, 1, 2, 3], 4), "[0, 1, 2, 3]"),
    ]
}

fn remove_peg(rules: Rules) -> Vec<Check> {
    vec![
        check("remove_peg(vec![3, 1, 4])", move || (rules.remove_peg)(vec![3, 1, 4]), "[3, 1]"),
        check("remove_peg(vec![5])", move || (rules.remove_peg)(vec![5]), "[]"),
        check("remove_peg(vec![])", move || (rules.remove_peg)(vec![]), "[]"),
    ]
}

fn is_complete(rules: Rules) -> Vec<Check> {
    vec![
        check("is_complete(&[0, 1, 2, 3])", move || (rules.is_complete)(&[0, 1, 2, 3]), "true"),
        check("is_complete(&[5, 5, 5])", move || (rules.is_complete)(&[5, 5, 5]), "false"),
        check("is_complete(&[])", move || (rules.is_complete)(&[]), "false"),
    ]
}

fn random_code(rules: Rules) -> Vec<Check> {
    vec![
        check("random_code(4, 6, &mut || 0.0)", move || (rules.random_code)(4, 6, &mut || 0.0), "[0, 0, 0, 0]"),
        check("random_code(4, 6, &mut || 0.5)", move || (rules.random_code)(4, 6, &mut || 0.5), "[3, 3, 3, 3]"),
        check(
            "random_code(3, 6, &mut random), where random() gives 0.1, then 0.4 and 0.99",
            move || (rules.random_code)(3, 6, &mut numbers(&[0.1, 0.4, 0.99])),
            "[0, 2, 5]",
        ),
        check(
            "random_code(5, 2, &mut random), where random() gives 0.9, then 0.2, 0.6, 0.4 and 0.5",
            move || (rules.random_code)(5, 2, &mut numbers(&[0.9, 0.2, 0.6, 0.4, 0.5])),
            "[1, 0, 1, 0, 1]",
        ),
    ]
}

fn exact_matches(rules: Rules) -> Vec<Check> {
    [([0, 1, 2, 3], [0, 1, 2, 3], 4), ([0, 1, 2, 3], [3, 2, 1, 0], 0), ([0, 2, 2, 3], [0, 0, 2, 5], 2), ([4, 0, 0, 5], [1, 2, 3, 5], 1)]
        .into_iter()
        .map(|(code, guess, expected)| {
            check(format!("exact_matches(&{code:?}, &{guess:?})"), move || (rules.exact_matches)(&code, &guess), expected.to_string())
                .with_context("in colors", in_colors(&code, &guess))
        })
        .collect()
}

fn color_counts(rules: Rules) -> Vec<Check> {
    vec![
        check("color_counts(&[0, 2, 2, 5])", move || (rules.color_counts)(&[0, 2, 2, 5]), "[1, 0, 2, 0, 0, 1]"),
        check("color_counts(&[3, 3, 3, 3])", move || (rules.color_counts)(&[3, 3, 3, 3]), "[0, 0, 0, 4, 0, 0]"),
        check("color_counts(&[])", move || (rules.color_counts)(&[]), "[0, 0, 0, 0, 0, 0]"),
    ]
}

fn answer(rules: Rules) -> Vec<Check> {
    [([0, 1, 2, 3], [0, 1, 2, 3], 4, 0), ([0, 1, 2, 3], [3, 2, 1, 0], 0, 4), ([0, 1, 2, 3], [0, 0, 0, 0], 1, 0), ([0, 2, 3, 3], [2, 0, 2, 2], 0, 2)]
        .into_iter()
        .map(|(code, guess, right_place, wrong_place)| {
            let expected = Answer { right_place, wrong_place };
            check(format!("answer(&{code:?}, &{guess:?})"), move || (rules.answer)(&code, &guess), format!("{expected:?}"))
                .with_context("in colors", in_colors(&code, &guess))
        })
        .collect()
}

fn is_solved(rules: Rules) -> Vec<Check> {
    [(4, 0, true), (3, 0, false), (0, 4, false), (2, 2, false)]
        .into_iter()
        .map(|(right_place, wrong_place, expected)| {
            let answer = Answer { right_place, wrong_place };
            check(format!("is_solved({answer:?})"), move || (rules.is_solved)(answer), expected.to_string())
        })
        .collect()
}

fn describe_count(codes: &[Code]) -> String {
    let mut different = codes.to_vec();
    different.sort();
    different.dedup();
    let kind = if different.len() == codes.len() { "all different" } else { "some of them the same" };
    format!("{} codes, {kind}", codes.len())
}

fn all_codes(rules: Rules) -> Vec<Check> {
    let list = |codes: &Vec<Code>| describe_codes(codes);
    vec![
        Check::new("all_codes(1, 3)", move || (rules.all_codes)(1, 3), describe_codes(&[vec![0], vec![1], vec![2]]), list),
        Check::new("all_codes(2, 2)", move || (rules.all_codes)(2, 2), describe_codes(&[vec![0, 0], vec![0, 1], vec![1, 0], vec![1, 1]]), list),
        Check::new(
            "all_codes(3, 2)",
            move || (rules.all_codes)(3, 2),
            describe_codes(&[
                vec![0, 0, 0],
                vec![0, 0, 1],
                vec![0, 1, 0],
                vec![0, 1, 1],
                vec![1, 0, 0],
                vec![1, 0, 1],
                vec![1, 1, 0],
                vec![1, 1, 1],
            ]),
            list,
        ),
        Check::new("all_codes(4, 6)", move || (rules.all_codes)(4, 6), "1296 codes, all different", |codes: &Vec<Code>| describe_count(codes)),
    ]
}

fn still_possible(rules: Rules) -> Vec<Check> {
    [
        (Vec::new(), some_codes()),
        (two_reds(), vec![vec![0, 0, 1, 1], vec![1, 1, 0, 0]]),
        (then_swapped(), vec![vec![0, 0, 1, 1]]),
        (all_wrong_place(), vec![vec![3, 2, 1, 0]]),
    ]
    .into_iter()
    .map(|(history, expected)| {
        let shown = describe_history(&history);
        Check::new(
            "still_possible(&codes, &history)",
            move || (rules.still_possible)(&some_codes(), &history),
            describe_codes(&expected),
            |codes: &Vec<Code>| describe_codes(codes),
        )
        .with_context("codes", describe_codes(&some_codes()))
        .with_context("history", shown)
    })
    .collect()
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "add_peg",
            file: "step01_add_peg.rs",
            goal: "Put the color you picked at the end of the guess, unless it is full.",
            hint: "let mut guess = guess; lets you change the guess. If guess.len() < CODE_LENGTH, guess.push(color); adds the color at the end. Return guess either way.",
            try_it: "Click the colors, or press the keys 1 to 6: pegs fill the row, four at most. There’s no taking them back yet.",
            checks: add_peg,
        },
        Step {
            name: "remove_peg",
            file: "step02_remove_peg.rs",
            goal: "Take the last peg off the guess.",
            hint: "let mut guess = guess; then guess.pop(); takes off the last peg, and does nothing to an empty Vec. Return guess after it. guess.len() - 1 would be a mistake here: for an empty guess, that’s below 0, and a usize can’t be.",
            try_it: "Pick a few colors, then press Backspace or the button next to the colors: the last peg comes off. The Check button doesn’t work yet.",
            checks: remove_peg,
        },
        Step {
            name: "is_complete",
            file: "step03_is_complete.rs",
            goal: "Find out whether the guess has all its pegs.",
            hint: "Compare guess.len() with CODE_LENGTH using ==, and return the result.",
            try_it: "Fill a row and press Check, or Enter: the guess stays on the board and the next row opens. No markers yet, and after 10 guesses the code shows: four reds, every time.",
            checks: is_complete,
        },
        Step {
            name: "random_code",
            file: "step04_random_code.rs",
            goal: "Make a code of random colors.",
            hint: "Start with an empty Vec: let mut code = Vec::new();. In a loop that runs length times, for _ in 0..length, push (random() * colors as f64) as usize: as usize drops everything after the decimal point. Then return code.",
            try_it: "Press Give up to see the hidden code, then New game and Give up again: a new code every time.",
            checks: random_code,
        },
        Step {
            name: "exact_matches",
            file: "step05_exact_matches.rs",
            goal: "Count the places where the code and the guess have the same color.",
            hint: "Make a counter, let mut count = 0;. Loop with for i in 0..code.len(), and add 1 to count when code[i] == guess[i]. Return count after the loop.",
            try_it: "Make a guess: it gets a dot for every peg of the right color in the right place. A right color in the wrong place doesn’t get anything yet.",
            checks: exact_matches,
        },
        Step {
            name: "color_counts",
            file: "step06_color_counts.rs",
            goal: "Count how many times each color is in a list.",
            hint: "for &color in pegs goes through the colors of the list one by one. Inside, counts[color] += 1; adds 1 to that color’s count. counts has to be let mut for that.",
            try_it: "Rings now show right colors in the wrong place. But guess four pegs of one color: if it’s in the code, you get four markers. Four pegs of the same color can’t be in the wrong place! You fix that next.",
            checks: color_counts,
        },
        Step {
            name: "answer",
            file: "step07_answer.rs",
            goal: "Count the right colors in the right place and in the wrong place, each color only as often as it is in the code.",
            hint: "let in_code = color_counts(code); and let in_guess = color_counts(guess);. Loop over the colors with for color in 0..6, adding in_code[color].min(in_guess[color]) to a total. Then wrong_place is the total minus right_place.",
            try_it: "Guess four pegs of one color again: now you only get dots, one for each time that color is in the code. Crack the code! The game doesn’t notice yet when you do.",
            checks: answer,
        },
        Step {
            name: "is_solved",
            file: "step08_is_solved.rs",
            goal: "Find out whether an answer means the code is cracked.",
            hint: "answer.right_place is the number of dots. Compare it with CODE_LENGTH.",
            try_it: "Crack the code: the game ends, tells you how many guesses you took and remembers your best. Can you do it in five?",
            checks: is_solved,
        },
        Step {
            name: "all_codes",
            file: "step09_all_codes.rs",
            goal: "Make a list of every code there is.",
            hint: "Two loops inside a third one: the outer loop runs length times, the one inside it goes through &codes, and the innermost one through the colors. Remember to put codes = longer; after the inner loops.",
            try_it: "Set Possible codes to Show: before your first guess, 1,296 codes could be the hidden one. The number doesn’t go down yet.",
            checks: all_codes,
        },
        Step {
            name: "still_possible",
            file: "step10_still_possible.rs",
            goal: "Keep the codes that would have given the same answer to every guess so far.",
            hint: "Make an empty Vec for the codes to keep. For each code in codes, history.iter().all(|turn| ...) is true when the test after |turn| is true for every turn. The test: answer(code, &turn.guess) == turn.answer, which compares both numbers. Push code.clone() when it is.",
            try_it: "Make a guess: the Possible number drops to the codes that fit every answer so far. When it says 1, you know the code. Now crack it in as few guesses as you can!",
            checks: still_possible,
        },
    ]
}
