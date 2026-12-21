//! The steps of Five Dice, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::describe::{describe_lower, describe_sheet};
use crate::model::{Category, LOWER, Sheet};

const NONE_KEPT: [bool; 5] = [false; 5];

/// Gives the numbers in values one after the other, for a random() that can be checked.
fn sequence(values: &'static [f64]) -> impl FnMut() -> f64 {
    let mut next = 0;
    move || {
        let value = values[next % values.len()];
        next += 1;
        value
    }
}

/// The counts that count_faces gives for these dice, worked out here so a check never depends on the learner's.
fn counts_of(dice: &[u32]) -> [u32; 7] {
    let mut counts = [0; 7];
    for (face, count) in counts.iter_mut().enumerate() {
        *count = dice.iter().filter(|&&die| die as usize == face).count() as u32;
    }
    counts
}

fn sheet_of(scores: &[(Category, u32)]) -> Sheet {
    scores.iter().copied().collect()
}

fn roll_dice(rules: Rules) -> Vec<Check> {
    let roll = move |call: &str, dice: [u32; 5], kept: [bool; 5], random: fn() -> Box<dyn FnMut() -> f64>, expected: &str| {
        check(call, move || (rules.roll_dice)(&dice, &kept, &mut *random()), expected)
            .with_context("dice", format!("{dice:?}"))
            .with_context("kept", format!("{kept:?}"))
    };
    vec![
        roll("roll_dice(&dice, &kept, &mut || 0.99)", [1; 5], NONE_KEPT, || Box::new(|| 0.99), "[6, 6, 6, 6, 6]"),
        roll("roll_dice(&dice, &kept, &mut || 0.0)", [6; 5], NONE_KEPT, || Box::new(|| 0.0), "[1, 1, 1, 1, 1]"),
        roll(
            "roll_dice(&dice, &kept, &mut random), where random() gives 0.0, then 0.2, 0.4, 0.6 and 0.8",
            [6; 5],
            NONE_KEPT,
            || Box::new(sequence(&[0.0, 0.2, 0.4, 0.6, 0.8])),
            "[1, 2, 3, 4, 5]",
        ),
        roll("roll_dice(&dice, &kept, &mut || 0.5)", [2, 3, 4, 5, 6], [true, false, true, false, false], || Box::new(|| 0.5), "[2, 4, 4, 4, 4]"),
    ]
}

fn count_faces(rules: Rules) -> Vec<Check> {
    const CASES: [&[u32]; 4] = [&[3, 1, 3, 6, 3], &[5, 5, 5, 5, 5], &[2, 6, 4, 1, 5], &[]];
    CASES.into_iter().map(|dice| check(format!("count_faces(&{dice:?})"), move || (rules.count_faces)(dice), format!("{:?}", counts_of(dice)))).collect()
}

fn sum_of_dice(rules: Rules) -> Vec<Check> {
    const CASES: [(&[u32], u32); 4] = [(&[1, 2, 3, 4, 5], 15), (&[6, 6, 6, 6, 6], 30), (&[2, 3, 3, 5, 1], 14), (&[], 0)];
    CASES.into_iter().map(|(dice, total)| check(format!("sum_of_dice(&{dice:?})"), move || (rules.sum_of_dice)(dice), total.to_string())).collect()
}

fn upper_score(rules: Rules) -> Vec<Check> {
    const CASES: [(&[u32], u32, u32); 4] = [(&[3, 1, 3, 6, 3], 3, 9), (&[3, 1, 3, 6, 3], 1, 1), (&[3, 1, 3, 6, 3], 5, 0), (&[6, 6, 6, 6, 6], 6, 30)];
    CASES
        .into_iter()
        .map(|(dice, face, score)| check(format!("upper_score(&{dice:?}, {face})"), move || (rules.upper_score)(dice, face), score.to_string()))
        .collect()
}

/// A check about the counts of some dice, which come with it.
fn counts_check<T: std::fmt::Debug + 'static>(call: String, dice: &'static [u32], run: impl Fn(&[u32]) -> T + 'static, expected: T) -> Check {
    check(call, move || run(&counts_of(dice)), format!("{expected:?}"))
        .with_context("dice", format!("{dice:?}"))
        .with_context("counts", format!("{:?}", counts_of(dice)))
}

fn has_of_a_kind(rules: Rules) -> Vec<Check> {
    const CASES: [(&[u32], u32, bool); 5] =
        [(&[4, 4, 2, 4, 6], 3, true), (&[4, 4, 2, 4, 4], 3, true), (&[5, 5, 5, 5, 5], 4, true), (&[4, 4, 2, 4, 4], 5, false), (&[1, 2, 2, 3, 3], 3, false)];
    CASES
        .into_iter()
        .map(|(dice, n, result)| counts_check(format!("has_of_a_kind(&counts, {n})"), dice, move |counts| (rules.has_of_a_kind)(counts, n), result))
        .collect()
}

fn is_full_house(rules: Rules) -> Vec<Check> {
    const CASES: [(&[u32], bool); 5] =
        [(&[2, 5, 2, 5, 5], true), (&[6, 1, 1, 6, 6], true), (&[2, 2, 2, 2, 5], false), (&[3, 3, 3, 3, 3], false), (&[1, 1, 2, 2, 3], false)];
    CASES
        .into_iter()
        .map(|(dice, result)| counts_check("is_full_house(&counts)".to_string(), dice, move |counts| (rules.is_full_house)(counts), result))
        .collect()
}

fn longest_run(rules: Rules) -> Vec<Check> {
    const CASES: [(&[u32], u32); 5] = [(&[3, 1, 4, 2, 6], 4), (&[6, 2, 5, 3, 4], 5), (&[1, 2, 4, 5, 6], 3), (&[2, 3, 2, 3, 6], 2), (&[5, 5, 5, 5, 5], 1)];
    CASES.into_iter().map(|(dice, run)| check(format!("longest_run(&{dice:?})"), move || (rules.longest_run)(dice), run.to_string())).collect()
}

fn score_for(rules: Rules) -> Vec<Check> {
    const CASES: [(&[u32], [u32; 7]); 5] = [
        (&[3, 3, 3, 3, 3], [15, 15, 0, 0, 0, 50, 15]),
        (&[2, 5, 2, 5, 5], [19, 0, 25, 0, 0, 0, 19]),
        (&[6, 6, 1, 6, 6], [25, 25, 0, 0, 0, 0, 25]),
        (&[4, 3, 1, 2, 4], [0, 0, 0, 30, 0, 0, 14]),
        (&[6, 2, 5, 3, 4], [0, 0, 0, 30, 40, 0, 20]),
    ];
    CASES
        .into_iter()
        .map(|(dice, scores)| {
            Check::new(
                format!("score_for(category, &{dice:?}) for each row of the lower half"),
                move || LOWER.map(|category| (rules.score_for)(category, dice)),
                describe_lower(&scores),
                |scores: &[u32; 7]| describe_lower(scores),
            )
        })
        .collect()
}

const THREE_OF_EACH: [(Category, u32); 6] =
    [(Category::Ones, 3), (Category::Twos, 6), (Category::Threes, 9), (Category::Fours, 12), (Category::Fives, 15), (Category::Sixes, 18)];

/// A check about a sheet, which comes with it.
fn sheet_check(call: &str, sheet: Sheet, run: fn(&Sheet) -> u32, expected: u32) -> Check {
    let shown = describe_sheet(&sheet);
    check(call, move || run(&sheet), expected.to_string()).with_context("sheet", shown)
}

fn upper_bonus(rules: Rules) -> Vec<Check> {
    let short =
        sheet_of(&[(Category::Ones, 2), (Category::Twos, 6), (Category::Threes, 9), (Category::Fours, 12), (Category::Fives, 15), (Category::Sixes, 18)]);
    let high = sheet_of(&[(Category::Fours, 16), (Category::Fives, 25), (Category::Sixes, 30), (Category::Chance, 30)]);
    let low = sheet_of(&[(Category::Ones, 4), (Category::Twos, 8), (Category::Threes, 9), (Category::FiveKind, 50), (Category::Chance, 25)]);
    [(Sheet::new(), 0), (sheet_of(&THREE_OF_EACH), 35), (short, 0), (high, 35), (low, 0)]
        .into_iter()
        .map(|(sheet, bonus)| sheet_check("upper_bonus(&sheet)", sheet, rules.upper_bonus, bonus))
        .collect()
}

fn total_score(rules: Rules) -> Vec<Check> {
    let mut full = sheet_of(&THREE_OF_EACH);
    full.extend([
        (Category::ThreeKind, 24),
        (Category::FourKind, 0),
        (Category::FullHouse, 25),
        (Category::SmallStraight, 30),
        (Category::LargeStraight, 0),
        (Category::FiveKind, 0),
        (Category::Chance, 21),
    ]);
    let short = sheet_of(&[
        (Category::Ones, 2),
        (Category::Twos, 4),
        (Category::Threes, 9),
        (Category::Fours, 8),
        (Category::Fives, 15),
        (Category::Sixes, 12),
        (Category::ThreeKind, 17),
        (Category::FourKind, 22),
        (Category::FullHouse, 25),
        (Category::SmallStraight, 30),
        (Category::LargeStraight, 40),
        (Category::FiveKind, 50),
        (Category::Chance, 23),
    ]);
    let three = sheet_of(&[(Category::Ones, 3), (Category::FullHouse, 25), (Category::Chance, 22)]);
    [(Sheet::new(), 0), (three, 50), (full, 198), (short, 257)]
        .into_iter()
        .map(|(sheet, total)| sheet_check("total_score(&sheet)", sheet, rules.total_score, total))
        .collect()
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "roll_dice",
            file: "step01_roll_dice.rs",
            goal: "Roll the dice you don't keep.",
            hint: "for (index, &die) in dice.iter().enumerate() gives each die with its index, and kept[index] says whether to keep it. (random() * 6.0) as u32 is a whole number from 0 to 5: add 1. Push each die onto a new Vec and return it.",
            try_it: "Press Roll: the dice land on random faces. Click a die to keep it, then roll again: only the others change. When you're done, pick any row on the sheet to end the turn.",
            checks: roll_dice,
        },
        Step {
            name: "count_faces",
            file: "step02_count_faces.rs",
            goal: "Count how many dice show each face.",
            hint: "Go through the dice with for &die in dice, and add 1 to the count for that face. An index has to be a usize: counts[die as usize] += 1.",
            try_it: "Keep matching dice and roll again until three of them match: the tray under the dice says Three of a kind. Four and five of a kind show up too.",
            checks: count_faces,
        },
        Step {
            name: "sum_of_dice",
            file: "step03_sum_of_dice.rs",
            goal: "Add up the dice.",
            hint: "Start with let mut total = 0, add each die to it in a for loop, and return total after the loop.",
            try_it: "Roll, then look at Chance on the sheet: it shows what your dice add up to. Click it to score that.",
            checks: sum_of_dice,
        },
        Step {
            name: "upper_score",
            file: "step04_upper_score.rs",
            goal: "Score the dice that show one face.",
            hint: "count_faces(dice)[face as usize] is how many dice show face, and each of them is worth face points. Or add up the dice that equal face in a loop.",
            try_it: "Roll: the rows from Ones to Sixes show what they would score. Keep the dice of one face, roll for more of them, then click its row.",
            checks: upper_score,
        },
        Step {
            name: "has_of_a_kind",
            file: "step05_has_of_a_kind.rs",
            goal: "Find out whether at least n dice show the same face.",
            hint: "Loop over the counts and return true as soon as one of them is n or more. After the loop, return false. counts.iter().any(|&count| count >= n) does the same in one line.",
            try_it: "Keep matching dice until four of them match: the tray now says Three of a kind as well as Four of a kind, because four 4s are three 4s too.",
            checks: has_of_a_kind,
        },
        Step {
            name: "is_full_house",
            file: "step06_is_full_house.rs",
            goal: "Spot three of one face and two of another.",
            hint: "counts.contains(&3) is true when some face shows on exactly three dice. You need that and the same for two: put them together with &&.",
            try_it: "Keep three of one face and two of another, or roll until you get them: the tray says Full house.",
            checks: is_full_house,
        },
        Step {
            name: "longest_run",
            file: "step07_longest_run.rs",
            goal: "Find the most faces in a row.",
            hint: "for face in 1..=6 goes through the faces, and dice.contains(&face) tells you whether a die shows one. longest.max(run) is the bigger of the two.",
            try_it: "Roll four faces in a row, such as 2 3 4 5: the tray says Small straight. With five in a row it says Large straight as well.",
            checks: longest_run,
        },
        Step {
            name: "score_for",
            file: "step08_score_for.rs",
            goal: "Score the six rows that need a combination.",
            hint: "A match arm can have a condition after the pattern: Category::FullHouse if is_full_house(&counts) => 25. A row the dice don't make goes on to the _ => 0 at the end.",
            try_it: "The whole sheet scores now: Three of a kind, Full house, the straights and Five of a kind show their points when your dice make them, and 0 when they don't.",
            checks: score_for,
        },
        Step {
            name: "upper_bonus",
            file: "step09_upper_bonus.rs",
            goal: "Give 35 points when Ones to Sixes add up to 63 or more.",
            hint: "Loop with for category in UPPER and add sheet.get(&category).copied().unwrap_or(0) to a total: a row that isn't on the sheet yet counts 0 that way.",
            try_it: "The Bonus row no longer gives away 35 points: you earn them when Ones to Sixes add up to 63 or more. The number beside Bonus shows how far you are.",
            checks: upper_bonus,
        },
        Step {
            name: "total_score",
            file: "step10_total_score.rs",
            goal: "Add up every score on the sheet, with the bonus.",
            hint: "Start with let mut total = upper_bonus(sheet), then add sheet.get(&category).copied().unwrap_or(0) for each category in CATEGORIES.",
            try_it: "Your score adds up as you play. Fill all 13 rows to finish the game: Best keeps your highest total.",
            checks: total_score,
        },
    ]
}
