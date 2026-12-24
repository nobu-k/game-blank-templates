//! Every lesson helps with some step, and most steps have a lesson.

use kit::lessons;

macro_rules! steps_of {
    ($($game:ident),* $(,)?) => {
        vec![$((stringify!($game), $game::learning($game::SOLUTION).steps.iter().map(|step| (step.name, step.hint)).collect::<Vec<_>>())),*]
    };
}

#[test]
fn every_lesson_is_offered_by_some_step() {
    let games = steps_of!(
        samegame, lightsout, fifteen, tictactoe, snake, minesweeper, memory, codebreaker, bricks, echo, fourinarow, sudoku,
        blocks, reversi, dotsandboxes, doubles, wordguess, pegsolitaire, flood, seabattle, mancala, twentyone, nonogram, towers,
        fivedice, maze, checkers,
    );
    assert_eq!(games.len(), classic_games::games().len(), "a game is missing here");
    let mut offered = std::collections::HashMap::new();
    let mut without = Vec::new();
    let mut steps = 0;
    for (game, list) in &games {
        for &(name, hint) in list {
            steps += 1;
            let found = lessons::for_step(game, name, hint);
            if found.is_empty() {
                without.push(format!("{game}: {name}"));
            }
            for lesson in found {
                *offered.entry(lesson.id).or_insert(0) += 1;
            }
        }
    }
    for lesson in lessons::all() {
        assert!(offered.contains_key(lesson.id), "no step offers the lesson {}", lesson.id);
    }
    assert!(without.len() * 10 < steps, "{} of {steps} steps have no lesson: {without:?}", without.len());
}
