use crate::extensions::version_shown;
use crate::store::ArrowStore;

const MOST_REPLACEMENTS: usize = 16;

pub fn identity_of(
    arrows: &ArrowStore,
    asked: &str,
) -> String {
    let mut current = asked.to_string();
    for _ in 0..MOST_REPLACEMENTS {
        if arrows.entry(&current).is_some() {
            return current;
        }
        let Some(next) = arrows.successor(&current) else {
            break;
        };
        current = next;
    }
    let entries = arrows.entries();
    version_shown(&entries, &current).map_or(current.clone(), |entry| entry.namespace.clone())
}
