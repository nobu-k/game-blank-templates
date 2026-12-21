//! Every game in one window:
//!
//!     cargo run                # pick a game from the list
//!     cargo run -- samegame    # or open one directly

fn main() -> kit::Result {
    kit::play(classic_games::games(), std::env::args().nth(1))
}
