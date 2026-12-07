use super::super::added_comments::tests::park_notes_of;

const GEAR: &str = "crates/widget/src/gear.rs";
const SPEC: &str = "hub-web/e2e/journeys/seat.journey.ts";
const HELPER: &str = "hub-web/e2e/journeys/seat.ts";
const SLEEP: &str = "await page.waitForTimeout(500);\n";

#[tokio::test]
async fn park_counts_a_sleep_added_to_a_journey_spec_and_still_parks() {
    let gear = "pub fn turn() { let _ = 2; }\n";
    for (case, path, expected) in [("journey_spec", SPEC, 1), ("helper_file", HELPER, 0)] {
        let notes = park_notes_of(&[(GEAR, gear), (path, SLEEP)]).await;
        assert_eq!(notes.matches("[G-180]").count(), expected, "{case}: {notes}");
        assert_eq!(notes.contains(&format!("- {path}:1")), expected == 1, "{case}: {notes}");
    }
}
