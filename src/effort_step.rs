//! Reasoning effort from the keyboard (v1
//! `composer/effortStep.ts` `stepEffort`, #494):
//! Ctrl+Shift+comma / period step once through the
//! model picker's range and stop at its ends, so
//! the press then passes through instead of being
//! swallowed. Refused steps are stepped over, never
//! onto; a value outside the range (a stale pick
//! the catalog no longer offers) enters at the
//! near end. Rune's catalog holds no picker
//! refusals yet, so the caller passes none; the
//! rule is ported whole for when it does.

/// One step from `value` in `direction` (-1 or 1),
/// or `None` at the end of the range.
#[must_use]
pub fn step_effort(
    steps: &[String],
    refused: &[&str],
    value: Option<&str>,
    direction: i8,
) -> Option<String> {
    let is_refused = |step: &String| refused.contains(&step.as_str());
    let at = value.and_then(|value| steps.iter().position(|step| step == value));
    let Some(at) = at else {
        // Outside the range: enter at the near end,
        // skipping a refused step there.
        return if direction > 0 {
            steps.iter().find(|step| !is_refused(step)).cloned()
        } else {
            steps.iter().rev().find(|step| !is_refused(step)).cloned()
        };
    };
    let mut next = at as i64 + i64::from(direction);
    while next >= 0 && next < steps.len() as i64 {
        let step = &steps[next as usize];
        if !is_refused(step) {
            return Some(step.clone());
        }
        next += i64::from(direction);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::step_effort;

    fn steps() -> Vec<String> {
        ["low", "medium", "high", "max"]
            .iter()
            .map(|step| (*step).to_owned())
            .collect()
    }

    #[test]
    fn each_press_steps_once_and_stops_at_the_ends() {
        // v1 effortStep.test.ts, verbatim cases.
        let steps = steps();
        assert_eq!(
            step_effort(&steps, &[], Some("medium"), 1).as_deref(),
            Some("high")
        );
        assert_eq!(
            step_effort(&steps, &[], Some("medium"), -1).as_deref(),
            Some("low")
        );
        assert_eq!(step_effort(&steps, &[], Some("max"), 1), None);
        assert_eq!(step_effort(&steps, &[], Some("low"), -1), None);
        // A stale value outside the range enters at
        // the near end.
        assert_eq!(
            step_effort(&steps, &[], Some("ultra"), 1).as_deref(),
            Some("low")
        );
        assert_eq!(
            step_effort(&steps, &[], None, -1).as_deref(),
            Some("max")
        );
        assert_eq!(step_effort(&[], &[], None, 1), None);
        assert_eq!(
            step_effort(&["only".to_owned()], &[], Some("only"), 1),
            None
        );
    }

    #[test]
    fn refused_steps_are_stepped_over_never_onto() {
        let steps = steps();
        assert_eq!(
            step_effort(&steps, &["high"], Some("medium"), 1).as_deref(),
            Some("max")
        );
        // A refused current effort stays steppable
        // away from, in both directions.
        assert_eq!(
            step_effort(&steps, &["high"], Some("high"), -1).as_deref(),
            Some("medium")
        );
        assert_eq!(
            step_effort(&steps, &["low"], Some("ultra"), 1).as_deref(),
            Some("medium")
        );
        assert_eq!(
            step_effort(&steps, &["max"], None, -1).as_deref(),
            Some("high")
        );
    }
}
