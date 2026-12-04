//! Fixed-slot assignment menu using the shared screen palette and text atlas.

use super::{
    BACKGROUND, BORDER, Frame, GAP, HEIGHT, MARGIN, PANEL, PRESSED, PRIMARY, SCALE, SECONDARY,
    WIDTH,
};

const CONTENT_WIDTH: usize = WIDTH - 2 * MARGIN;
const LABEL_WIDTH: usize = CONTENT_WIDTH - 2 * GAP;
const CAPTION_SCALE: usize = 1;
const RULE_HEIGHT: usize = 1;
const HEADER_BOTTOM: usize = 4 * MARGIN;
const CURRENT_TOP: usize = HEADER_BOTTOM + MARGIN;
const CURRENT_HEIGHT: usize = 6 * MARGIN;
const CHOICE_HEIGHT: usize = 4 * MARGIN;
const CANDIDATE_TOP: usize = CURRENT_TOP + CURRENT_HEIGHT + 4 * MARGIN;
const PREVIOUS_TOP: usize = CANDIDATE_TOP - 3 * MARGIN;
const NEXT_TOP: usize = CANDIDATE_TOP + CHOICE_HEIGHT + MARGIN;
const FOOTER_TOP: usize = HEIGHT - 7 * MARGIN;
const FOOTER_LINE_HEIGHT: usize = 2 * MARGIN;

pub(super) fn render(
    frame: &mut Frame,
    button: &str,
    current: &str,
    previous: Option<&str>,
    candidate: &str,
    next: Option<&str>,
) {
    frame.text(MARGIN, MARGIN, "ASSIGN FX", SCALE, PRIMARY);
    label(
        frame,
        WIDTH * 3 / 4,
        MARGIN,
        button,
        WIDTH / 2 - 2 * MARGIN,
        PRIMARY,
    );
    frame.rect(MARGIN, HEADER_BOTTOM, CONTENT_WIDTH, RULE_HEIGHT, BORDER);

    frame.rect(MARGIN, CURRENT_TOP, CONTENT_WIDTH, CURRENT_HEIGHT, PANEL);
    frame.text(
        MARGIN + GAP,
        CURRENT_TOP + GAP,
        "CURRENT",
        CAPTION_SCALE,
        SECONDARY,
    );
    label(
        frame,
        WIDTH / 2,
        CURRENT_TOP + 2 * MARGIN + GAP,
        current,
        LABEL_WIDTH,
        PRIMARY,
    );

    if let Some(previous) = previous {
        label(
            frame,
            WIDTH / 2,
            PREVIOUS_TOP,
            previous,
            LABEL_WIDTH,
            SECONDARY,
        );
    }
    frame.rect(MARGIN, CANDIDATE_TOP, CONTENT_WIDTH, CHOICE_HEIGHT, PRESSED);
    label(
        frame,
        WIDTH / 2,
        CANDIDATE_TOP + MARGIN,
        candidate,
        LABEL_WIDTH,
        BACKGROUND,
    );
    if let Some(next) = next {
        label(frame, WIDTH / 2, NEXT_TOP, next, LABEL_WIDTH, SECONDARY);
    }

    frame.rect(MARGIN, FOOTER_TOP, CONTENT_WIDTH, RULE_HEIGHT, BORDER);
    for (index, instruction) in [
        "TURN MOVE TO SCROLL",
        "PRESS LOOP TO CONFIRM",
        "PRESS MOVE TO CANCEL",
    ]
    .into_iter()
    .enumerate()
    {
        frame.centered_text(
            WIDTH / 2,
            FOOTER_TOP + MARGIN + index * FOOTER_LINE_HEIGHT,
            instruction,
            SCALE,
            if index == 1 { PRIMARY } else { SECONDARY },
        );
    }
}

fn label(frame: &mut Frame, center: usize, y: usize, text: &str, width: usize, ink: u16) {
    // Catalog labels may use title case; the embedded atlas contains capitals.
    let mut text = text.to_ascii_uppercase();
    let scale = if Frame::text_width(&text, SCALE) <= width {
        SCALE
    } else {
        CAPTION_SCALE
    };
    if Frame::text_width(&text, scale) > width {
        let available = width - Frame::text_width("...", scale);
        while Frame::text_width(&text, scale) > available {
            text.pop();
        }
        text.push_str("...");
    }
    frame.centered_text(center, y, &text, scale, ink);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screens::page::{self, Page};

    fn menu(
        previous: Option<&'static str>,
        candidate: &'static str,
        next: Option<&'static str>,
    ) -> Frame {
        let mut frame = Frame::default();
        page::render(
            &Page::FxAssignment {
                button: "FX 1",
                current: "Echo",
                previous,
                candidate,
                next,
            },
            &mut frame,
        );
        frame
    }

    #[test]
    fn assignment_fields_change_only_their_own_fixed_slots() {
        let original = menu(Some("Echo"), "Reverb", Some("Flanger"));
        for (button, current, previous, candidate, next, rows) in [
            (
                "FX 2",
                "Echo",
                "Echo",
                "Reverb",
                "Flanger",
                0..HEADER_BOTTOM,
            ),
            (
                "FX 1",
                "Filter",
                "Echo",
                "Reverb",
                "Flanger",
                CURRENT_TOP..CURRENT_TOP + CURRENT_HEIGHT,
            ),
            (
                "FX 1",
                "Echo",
                "Filter",
                "Reverb",
                "Flanger",
                PREVIOUS_TOP..PREVIOUS_TOP + 2 * MARGIN,
            ),
            (
                "FX 1",
                "Echo",
                "Echo",
                "Filter",
                "Flanger",
                CANDIDATE_TOP..CANDIDATE_TOP + CHOICE_HEIGHT,
            ),
            (
                "FX 1",
                "Echo",
                "Echo",
                "Reverb",
                "Filter",
                NEXT_TOP..NEXT_TOP + 2 * MARGIN,
            ),
        ] {
            let mut changed = Frame::default();
            page::render(
                &Page::FxAssignment {
                    button,
                    current,
                    previous: Some(previous),
                    candidate,
                    next: Some(next),
                },
                &mut changed,
            );
            let pixels = rows.start * WIDTH..rows.end * WIDTH;
            assert_ne!(
                original.pixels[pixels.clone()],
                changed.pixels[pixels.clone()]
            );
            assert_eq!(
                original.pixels[..pixels.start],
                changed.pixels[..pixels.start]
            );
            assert_eq!(original.pixels[pixels.end..], changed.pixels[pixels.end..]);
        }
        assert_eq!(original.pixels[CURRENT_TOP * WIDTH + MARGIN], PANEL);
        assert_eq!(original.pixels[CANDIDATE_TOP * WIDTH + MARGIN], PRESSED);
    }

    #[test]
    fn absent_neighbors_clear_reused_slots_without_moving_candidate() {
        for (previous, next) in [(None, Some("Flanger")), (Some("Echo"), None), (None, None)] {
            let expected = menu(previous, "Reverb", next);
            let mut reused = menu(Some("Echo"), "Reverb", Some("Flanger"));
            page::render(
                &Page::FxAssignment {
                    button: "FX 1",
                    current: "Echo",
                    previous,
                    candidate: "Reverb",
                    next,
                },
                &mut reused,
            );
            assert_eq!(reused.pixels, expected.pixels);
            for (neighbor, top) in [(previous, PREVIOUS_TOP), (next, NEXT_TOP)] {
                if neighbor.is_none() {
                    assert!(
                        reused.pixels[top * WIDTH..(top + 2 * MARGIN) * WIDTH]
                            .iter()
                            .all(|&pixel| pixel == BACKGROUND)
                    );
                }
            }
        }
    }

    #[test]
    fn long_labels_stay_inside_their_slot_and_preserve_screen_margins() {
        let long = concat!(
            "A VERY LONG EFFECT ASSIGNMENT THAT WILL NOT FIT AT NATIVE SIZE ",
            "EVEN AT THE SMALLEST FONT SIZE AND MUST BE SHORTENED TO THE AVAILABLE WIDTH"
        );
        let frame = menu(Some(long), long, Some(long));
        for row in frame.pixels.chunks_exact(WIDTH) {
            assert!(row[..MARGIN].iter().all(|&pixel| pixel == BACKGROUND));
            assert!(
                row[WIDTH - MARGIN..]
                    .iter()
                    .all(|&pixel| pixel == BACKGROUND)
            );
        }
        assert!(
            frame.pixels[(HEIGHT - GAP) * WIDTH..]
                .iter()
                .all(|&pixel| pixel == BACKGROUND)
        );
        let short = menu(Some("Echo"), "Reverb", Some("Flanger"));
        assert_eq!(
            frame.pixels[FOOTER_TOP * WIDTH..],
            short.pixels[FOOTER_TOP * WIDTH..],
        );
    }

    #[test]
    fn assignment_selection_is_steady_and_clears_when_returning_to_existing_page() {
        let assignment = Page::FxAssignment {
            button: "FX 2",
            current: "Echo",
            previous: None,
            candidate: "Reverb",
            next: Some("Flanger"),
        };
        let mut bright = Frame::default();
        let mut dim = Frame::default();
        page::render_phase(&assignment, &mut bright, true);
        page::render_phase(&assignment, &mut dim, false);
        assert!(!assignment.selecting());
        assert_eq!(bright.pixels, dim.pixels);

        let info = Page::Info(page::Info::default());
        page::render(&info, &mut bright);
        let mut fresh = Frame::default();
        page::render(&info, &mut fresh);
        assert_eq!(bright.pixels, fresh.pixels);
    }
}
