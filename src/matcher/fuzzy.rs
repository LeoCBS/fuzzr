/// Fuzzy score: simple subsequence match
pub fn score(query: &str, text: &str) -> Option<i32> {
    let mut score = 0;
    let mut q_chars = query.chars();
    let mut current = q_chars.next()?;

    for c in text.chars() {
        if c.eq_ignore_ascii_case(&current) {
            score += 10;
            match q_chars.next() {
                Some(next) => current = next,
                None => return Some(score),
            }
        } else {
            score -= 1;
        }
    }

    None
}

#[cfg(test)]
pub mod test {
    use crate::matcher::fuzzy;

    #[test]
    fn test_fuzzy_score() {
        assert_eq!(fuzzy::score("leo", "leonardo cesar borges"), Some(30));
    }
}
