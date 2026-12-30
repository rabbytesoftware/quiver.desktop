const MARKS: [char; 3] = ['-', '*', '_'];
const LEAST: usize = 3;

pub(super) fn is_a_rule(line: &str) -> bool {
    MARKS.iter().any(|mark| {
        let marks = line.chars().filter(|letter| !letter.is_whitespace());
        marks.clone().count() >= LEAST && marks.clone().all(|letter| letter == *mark)
    })
}
