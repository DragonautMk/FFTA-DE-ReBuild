//! Standalone experiment for the EUR AI candidate priority-100 rule.
//!
//! This model is not connected to the game, guest memory or the asset pipeline.
//! Its inputs are already-decoded candidate values and priority bytes; see
//! `docs/rom_data_gameplay.md` for the evidence and unverified integration.

/// The two candidate fields used by the priority-100 assignment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Candidate {
    /// Signed candidate value; its wider gameplay meaning is not assumed here.
    pub value: i16,
    /// Existing priority byte, changed to 100 only when the rule selects it.
    pub priority: u8,
}

/// Apply the documented priority-100 rule to one decoded candidate group.
///
/// An empty group is left untouched. If the first value is positive, the last
/// positive candidate before the first negative one is selected; zero values
/// between them are ignored. The last candidate is always selected in a
/// nonempty group. Other priorities and every candidate value are preserved.
///
/// This is an isolated source model, not a replacement for guest execution.
pub fn assign_priority_100(candidates: &mut [Candidate]) {
    if candidates
        .first()
        .is_some_and(|candidate| candidate.value > 0)
    {
        let mut last_positive = 0;
        for index in 1..candidates.len() {
            match candidates[index].value.cmp(&0) {
                std::cmp::Ordering::Greater => last_positive = index,
                std::cmp::Ordering::Less => {
                    candidates[last_positive].priority = 100;
                    break;
                }
                std::cmp::Ordering::Equal => {}
            }
        }
    }

    if let Some(last) = candidates.last_mut() {
        last.priority = 100;
    }
}

#[cfg(test)]
mod tests {
    use super::{assign_priority_100, Candidate};

    fn group(values: &[i16]) -> Vec<Candidate> {
        values
            .iter()
            .enumerate()
            .map(|(index, &value)| Candidate {
                value,
                priority: 10 + index as u8,
            })
            .collect()
    }

    fn priorities(candidates: &[Candidate]) -> Vec<u8> {
        candidates
            .iter()
            .map(|candidate| candidate.priority)
            .collect()
    }

    #[test]
    fn empty_and_single_candidate_groups() {
        let mut empty = group(&[]);
        assign_priority_100(&mut empty);
        assert!(empty.is_empty());

        for value in [i16::MIN, 0, i16::MAX] {
            let mut candidates = group(&[value]);
            assign_priority_100(&mut candidates);
            assert_eq!(
                candidates,
                [Candidate {
                    value,
                    priority: 100
                }]
            );
        }
    }

    #[test]
    fn nonpositive_first_value_only_selects_last() {
        for values in [[0, 7, -9, 2], [-1, 7, -9, 2]] {
            let mut candidates = group(&values);
            assign_priority_100(&mut candidates);
            assert_eq!(priorities(&candidates), [10, 11, 12, 100]);
        }
    }

    #[test]
    fn zeroes_do_not_break_the_positive_run() {
        let mut candidates = group(&[4, 0, 9, 0, -2, 1, -3]);
        assign_priority_100(&mut candidates);
        assert_eq!(priorities(&candidates), [10, 11, 100, 13, 14, 15, 100]);
    }

    #[test]
    fn no_negative_means_only_last_is_selected() {
        for values in [[5, 0, 7, 0], [1, 2, 3, 4]] {
            let mut candidates = group(&values);
            assign_priority_100(&mut candidates);
            assert_eq!(priorities(&candidates), [10, 11, 12, 100]);
        }
    }

    #[test]
    fn signed_boundaries_and_original_fields_are_preserved() {
        let mut candidates = vec![
            Candidate {
                value: i16::MAX,
                priority: 255,
            },
            Candidate {
                value: 0,
                priority: 0,
            },
            Candidate {
                value: i16::MIN,
                priority: 91,
            },
        ];
        assign_priority_100(&mut candidates);
        assert_eq!(
            candidates,
            [
                Candidate {
                    value: i16::MAX,
                    priority: 100
                },
                Candidate {
                    value: 0,
                    priority: 0
                },
                Candidate {
                    value: i16::MIN,
                    priority: 100
                },
            ]
        );
    }

    #[test]
    fn every_short_sign_pattern_matches_the_rule() {
        // Independent selection oracle: start with the last index; if the
        // first is positive and any later value is negative, also select the
        // last positive in the prefix before that first negative.
        for len in 0..=8 {
            for mut encoded in 0..3_usize.pow(len as u32) {
                let mut values = Vec::with_capacity(len);
                for _ in 0..len {
                    values.push([-1, 0, 1][encoded % 3]);
                    encoded /= 3;
                }
                let mut expected = group(&values);
                if let Some(last) = expected.last_mut() {
                    last.priority = 100;
                }
                if values.first().is_some_and(|&value| value > 0) {
                    if let Some(first_negative) = values.iter().position(|&value| value < 0) {
                        let last_positive = values[..first_negative]
                            .iter()
                            .rposition(|&value| value > 0)
                            .unwrap();
                        expected[last_positive].priority = 100;
                    }
                }
                let mut actual = group(&values);
                assign_priority_100(&mut actual);
                assert_eq!(actual, expected, "values={values:?}");
            }
        }
    }
}
