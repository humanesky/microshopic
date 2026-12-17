/// The option that `word` is most likely a misspelling of, if any is close enough.
///
/// Allows a single typo. Two would already turn "unavailable" into "available".
pub(crate) fn closest<'a>(word: &str, options: &[&'a str]) -> Option<&'a str> {
    let word = word.to_lowercase();
    options
        .iter()
        .map(|option| (distance(&word, option), *option))
        .filter(|(distance, _)| *distance <= 1)
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, option)| option)
}

/// Edit distance in which swapping two neighbouring letters counts as one edit.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut before_previous: Vec<usize> = Vec::new();
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    let mut last_a = None;

    for (row, char_a) in a.chars().enumerate() {
        let mut current = vec![row + 1];
        let mut left = row + 1;
        let mut last_b = None;
        for (column, &char_b) in b.iter().enumerate() {
            let at =
                |cells: &[usize], index: usize| cells.get(index).copied().unwrap_or(usize::MAX);
            let replace = at(&previous, column) + usize::from(char_a != char_b);
            let mut best = replace.min(at(&previous, column + 1) + 1).min(left + 1);
            if column > 0 && last_a == Some(char_b) && last_b == Some(char_a) {
                best = best.min(at(&before_previous, column - 1).saturating_add(1));
            }
            current.push(best);
            left = best;
            last_b = Some(char_b);
        }
        before_previous = std::mem::replace(&mut previous, current);
        last_a = Some(char_a);
    }
    previous.last().copied().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_misspellings_but_not_other_words() {
        let keys = ["name", "price", "status", "order"];
        for (word, expected) in [
            ("nmae", Some("name")),
            ("Name", Some("name")),
            ("prise", Some("price")),
            ("pirce", Some("price")),
            ("statsu", Some("status")),
            ("size", None),
            ("date", None),
            ("", None),
        ] {
            assert_eq!(closest(word, &keys), expected, "{word}");
        }
    }
}
