//! Runs every piece of code in the lessons, so the right answers are always right.

use std::collections::HashSet;
use std::path::Path;

use kit::lessons::{self, Code, PANICS, Question};

/// The code without any spaces or line breaks.
fn squeeze(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// The text the window shows is the code that runs.
fn check_same_code(code: &Code, problems: &mut Vec<String>) {
    if squeeze(code.text) != squeeze(code.tokens) {
        problems.push(format!("the text isn't the code that runs:\n{}\n---\n{}", code.text, code.tokens));
    }
}

#[test]
fn every_question_gives_its_first_choice_and_no_other() {
    let mut problems = Vec::new();
    for lesson in lessons::all() {
        for question in &lesson.questions {
            match question {
                Question::Code { code, choices, .. } => {
                    check_same_code(code, &mut problems);
                    let got = lessons::outcome(code);
                    if got != choices[0] {
                        problems.push(format!("{}: this gives {got}, not {}:\n{}", lesson.id, choices[0], code.text));
                    }
                    if choices.iter().collect::<HashSet<_>>().len() != choices.len() {
                        problems.push(format!("{}: two choices are the same: {choices:?}", lesson.id));
                    }
                }
                Question::Pick { target, choices, .. } => {
                    for (index, choice) in choices.iter().enumerate() {
                        check_same_code(choice, &mut problems);
                        let got = lessons::outcome(choice);
                        if (got == *target) != (index == 0) {
                            problems.push(format!("{}: {} gives {got}, and the target is {target}", lesson.id, choice.text));
                        }
                    }
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n\n"));
}

#[test]
fn every_example_runs() {
    let mut problems = Vec::new();
    for lesson in lessons::all() {
        check_same_code(&lesson.example, &mut problems);
        if lessons::outcome(&lesson.example) == PANICS {
            problems.push(format!("{}: the example panics", lesson.id));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n\n"));
}

#[test]
fn every_lesson_has_a_few_questions_and_points_only_at_lessons_that_exist() {
    let ids: Vec<&str> = lessons::all().iter().map(|lesson| lesson.id).collect();
    assert_eq!(ids.iter().collect::<HashSet<_>>().len(), ids.len(), "two lessons have the same id");
    for lesson in lessons::all() {
        assert!(lesson.questions.len() >= 3, "{} needs more questions", lesson.id);
        assert!(!lesson.code.is_empty() || !lesson.hint.is_empty(), "{} can't be found in any step", lesson.id);
        for id in lesson.before {
            assert!(ids.contains(id), "{} points at {id}, which doesn't exist", lesson.id);
        }
        for paragraph in lesson.explain.iter().copied().chain(lesson.questions.iter().map(|question| match question {
            Question::Code { why, .. } | Question::Pick { why, .. } => *why,
        })) {
            assert_eq!(paragraph.matches('`').count() % 2, 0, "{}: a backtick without its partner in {paragraph:?}", lesson.id);
        }
    }
}

#[test]
fn the_right_answer_is_not_always_in_the_same_place() {
    let firsts: Vec<usize> = lessons::all()
        .iter()
        .flat_map(|lesson| &lesson.questions)
        .map(|question| match question {
            Question::Code { choices, .. } => lessons::mixed_up(choices.len(), &choices.join("\n")),
            Question::Pick { choices, .. } => {
                lessons::mixed_up(choices.len(), &choices.iter().map(|code| code.text).collect::<Vec<_>>().join("\n"))
            }
        })
        .map(|order| order.iter().position(|&choice| choice == 0).unwrap())
        .collect();
    for place in 0..3 {
        let count = firsts.iter().filter(|&&first| first == place).count();
        assert!(count * 6 > firsts.len(), "the right answer is in place {place} in {count} of {} questions", firsts.len());
    }
}

#[test]
fn mixes_up_every_choice_once() {
    for count in 1..6 {
        let mut order = lessons::mixed_up(count, "seed");
        order.sort();
        assert_eq!(order, (0..count).collect::<Vec<_>>());
    }
    assert_eq!(lessons::mixed_up(5, "a"), lessons::mixed_up(5, "a"), "the same seed gives the same order");
}

#[test]
fn patterns_find_words_and_indexing() {
    assert!(lessons::has("board[row][col]", "#["));
    assert!(!lessons::has("vec![0; 3]", "#["));
    assert!(lessons::has("for row in 0..4 {", "for # in"));
    assert!(lessons::has("Cell { col: 1, ..cell }", "# { #: "));
    assert!(!lessons::has("if x { return }", "# { #: "));
    assert!(lessons::has("&v[1..3]", "[#..#]"));
    assert!(!lessons::has("for i in 0..3", "[#..#]"));
}

fn game_source(game: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../games").join(game).join("src/game.rs");
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn finds_a_function_and_its_helpers_without_comments() {
    let source = game_source("samegame");
    let function = lessons::function_source(&source, "group_at").unwrap();
    assert_eq!(function.signature.trim(), "pub fn group_at(board: &Board, start: Cell) -> Vec<Tile>");
    assert!(function.body.contains("fn visit("), "the helper that group_at calls belongs to it");
    assert!(!function.body.contains("pub fn is_removable"), "the next function doesn't");
    assert!(!function.body.contains("//"));
    assert_eq!(lessons::function_source(&source, "no_such_function"), None);
}

#[test]
fn finds_what_the_finished_function_uses() {
    let offered = |game: &str, name: &str, hint: &str| -> Vec<&str> {
        let source = game_source(game);
        lessons::lessons_for(lessons::function_source(&source, name).as_ref(), hint).iter().map(|lesson| lesson.id).collect()
    };
    let remove = offered("samegame", "remove_from_column", "");
    for id in ["closures", "filter", "contains", "copies", "map"] {
        assert!(remove.contains(&id), "remove_from_column: {id} isn't in {remove:?}");
    }
    let random = offered("samegame", "random_color", "");
    assert!(random.contains(&"as") && random.contains(&"random"), "{random:?}");
    assert!(!random.contains(&"filter"), "{random:?}");
    let lit = offered("lightsout", "count_lit", "");
    assert!(lit.contains(&"flatten") && lit.contains(&"filter") && lit.contains(&"count-sum"), "{lit:?}");
    let tile = offered("samegame", "tile_at", "");
    assert!(tile.contains(&"get") && tile.contains(&"option"), "{tile:?}");
    assert!(!offered("samegame", "is_removable", "").contains(&"map"));
    assert!(offered("samegame", "no_such_function", "Use .zip( here.").contains(&"enumerate"), "a hint alone is enough");
}
