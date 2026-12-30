pub(super) fn append_capped<T>(
    list: &mut Vec<T>,
    more: Vec<T>,
    cap: usize,
) {
    list.extend(more);
    let over = list.len().saturating_sub(cap);
    list.drain(..over);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_keeps_its_newest_up_to_its_cap() {
        for (list, more, cap, wanted) in [
            (vec![1, 2], vec![3], 5, vec![1, 2, 3]),
            (vec![1, 2, 3], vec![4, 5, 6], 4, vec![3, 4, 5, 6]),
            (vec![1, 2, 3, 4], vec![], 2, vec![3, 4]),
            (vec![1], vec![2, 3, 4, 5], 2, vec![4, 5]),
            (vec![], vec![], 2, vec![]),
        ] {
            let mut kept = list;
            append_capped(&mut kept, more, cap);
            assert_eq!(kept, wanted);
        }
    }
}
