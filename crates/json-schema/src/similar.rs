use core::range::Range;

/// Takes the key closest to `name` out of `spare`, so that no key is used twice
pub fn take_closest(name: &str, spare: &mut Vec<(&str, Range<usize>)>) -> Option<Range<usize>> {
    let (_, closest) = spare
        .iter()
        .enumerate()
        .filter_map(|(i, (key, _))| Some((distance(name, key)?, i)))
        .min()?;
    Some(spare.remove(closest).1)
}

fn distance(name: &str, key: &str) -> Option<usize> {
    let distance = strsim::osa_distance(&name.to_lowercase(), &key.to_lowercase());
    (distance <= name.chars().count() / 3).then_some(distance)
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::case("Port", "port", Some(0))]
    #[case::short_case("ID", "id", Some(0))]
    #[case::transposed("port", "prot", Some(1))]
    #[case::deleted("port", "prt", Some(1))]
    #[case::two_edits_short("port", "pr", None)]
    #[case::two_edits_long("timeout", "timeout__", Some(2))]
    #[case::three_edits_long("timeout", "tmot", None)]
    #[case::two_letters("id", "ip", None)]
    #[case::counts_chars("né", "ne", None)]
    fn close_names(#[case] name: &str, #[case] key: &str, #[case] expected: Option<usize>) {
        assert_eq!(distance(name, key), expected);
    }
}
