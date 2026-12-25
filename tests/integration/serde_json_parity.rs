use jjpwrgem_parse::{SyntaxOptions, validate_str};
use serde::de::IgnoredAny;

const ALPHABET: [char; 11] = ['1', '0', '-', '.', 'e', 'E', '+', ' ', '[', ']', ','];
const MAX_LEN: u32 = 6;

#[test]
fn accepts_the_same_short_inputs_as_serde_json() {
    let mut input = String::new();
    let mut mismatches = Vec::new();

    for len in 0..=MAX_LEN {
        for mut index in 0..ALPHABET.len().pow(len) {
            input.clear();
            for _ in 0..len {
                input.push(ALPHABET[index % ALPHABET.len()]);
                index /= ALPHABET.len();
            }

            let ours = validate_str(&input, SyntaxOptions::JSON).is_ok();
            let theirs = serde_json::from_str::<IgnoredAny>(&input).is_ok();
            if ours != theirs {
                mismatches.push(input.clone());
            }
        }
    }

    assert!(
        mismatches.is_empty(),
        "{} mismatches, such as {:?}",
        mismatches.len(),
        &mismatches[..mismatches.len().min(20)]
    );
}
