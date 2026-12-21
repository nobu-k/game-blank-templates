//! Cards as text, for tests and for the learner's checks.

use crate::model::{Card, Status};

/// Builds cards from a list such as "0 up, 1 down, 0 found": a picture and a
/// status for each card, in order.
pub fn cards_from(list: &str) -> Vec<Card> {
    list.split(',')
        .map(|each| {
            let mut words = each.split_whitespace();
            let picture = words.next().and_then(|word| word.parse().ok()).expect("a picture number");
            let status = match words.next() {
                Some("up") => Status::Up,
                Some("found") => Status::Found,
                _ => Status::Down,
            };
            Card { picture, status }
        })
        .collect()
}

/// Draws cards as a table with a column for each card, the way the checks show them.
pub fn describe_cards(cards: &[Card]) -> String {
    if cards.is_empty() {
        return "no cards".to_owned();
    }
    let rows: [(&str, Vec<String>); 3] = [
        ("index", (0..cards.len()).map(|index| index.to_string()).collect()),
        ("picture", cards.iter().map(|card| card.picture.to_string()).collect()),
        ("status", cards.iter().map(|card| format!("{:?}", card.status)).collect()),
    ];
    // At least as wide as Found, so tables of the same cards line up.
    let width = rows.iter().flat_map(|(_, cells)| cells.iter().map(String::len)).fold(5, usize::max);
    rows.iter()
        .map(|(label, cells)| {
            let mut line = format!("{label:<8}");
            for cell in cells {
                line.push_str(&format!("{cell:<width$} ", width = width));
            }
            line.trim_end().to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
