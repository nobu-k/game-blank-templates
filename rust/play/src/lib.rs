//! The list of games. Add a game here to put it in the window.

pub fn games() -> Vec<kit::Entry> {
    vec![samegame::entry(), lightsout::entry(), fifteen::entry(), tictactoe::entry(), snake::entry(), minesweeper::entry(), memory::entry(), codebreaker::entry(), bricks::entry(), echo::entry(), fourinarow::entry(), sudoku::entry(), blocks::entry(), reversi::entry(), dotsandboxes::entry(), doubles::entry(), wordguess::entry(), pegsolitaire::entry(), flood::entry(), seabattle::entry(), mancala::entry(), twentyone::entry(), nonogram::entry(), towers::entry(), fivedice::entry(), maze::entry(), checkers::entry()]
}
