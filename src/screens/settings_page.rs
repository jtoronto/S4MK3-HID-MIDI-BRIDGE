use super::{
    BACKGROUND, BORDER, Frame, HEIGHT, MARGIN, PANEL, PRESSED, PRIMARY, SECONDARY, SettingsPage,
    WIDTH, rgb,
};

const CONTENT: usize = WIDTH - 2 * MARGIN;
const ROW_HEIGHT: usize = 32;
const GLOBAL_ROW: usize = 122;
const FOOTER: usize = HEIGHT - 32;
const SAVED_GREEN: u16 = rgb(0, 220, 80);
const _: () = assert!(GLOBAL_ROW + 2 * ROW_HEIGHT + 4 <= FOOTER);

pub(super) fn render(page: SettingsPage, frame: &mut Frame) {
    let title = match page {
        SettingsPage::Root { .. } => "SETTINGS",
        SettingsPage::Resonance { .. } => "GLOBAL / FILTER RESONANCE",
        SettingsPage::DeckFx { .. } => "GLOBAL / DECK FX SELECTION",
    };
    frame.text(MARGIN, 10, title, 2, PRIMARY);
    frame.rect(MARGIN, 37, CONTENT, 1, BORDER);
    match page {
        SettingsPage::Root {
            deck,
            stems_eq,
            global,
            fx_selected,
            favorites,
        } => {
            let deck = ["A", "B", "C", "D"]
                .get(usize::from(deck))
                .copied()
                .unwrap_or("?");
            let state = match stems_eq {
                Some(true) => "ON",
                Some(false) => "OFF",
                None => "UNKNOWN",
            };
            frame.text(MARGIN, 45, &format!("DECK {deck}"), 2, SECONDARY);
            row(
                frame,
                66,
                &format!("STEMS EQ  {state}"),
                !global && !fx_selected,
            );
            frame.text(MARGIN, 102, "GLOBAL", 2, SECONDARY);
            row(
                frame,
                GLOBAL_ROW,
                "FILTER RESONANCE",
                global && !fx_selected,
            );
            let mode = if favorites { "FAVORITES" } else { "ALL" };
            row(
                frame,
                GLOBAL_ROW + ROW_HEIGHT + 4,
                &format!("DECK FX SELECTION  {mode}"),
                fx_selected,
            );
        }
        SettingsPage::DeckFx { favorites } => {
            row(frame, 66, "ALL", !favorites);
            row(frame, 102, "FAVORITES", favorites);
        }
        SettingsPage::Resonance {
            reported,
            edit,
            saved,
        } => {
            let value = edit.or(reported);
            let label = value.map_or_else(
                || "UNKNOWN".into(),
                |v| format!("{}%", (100 * u16::from(v) + 63) / 127),
            );
            frame.centered_text(WIDTH / 2, 65, &label, 3, PRIMARY);
            if saved {
                frame.text(240, 69, "SAVED", 2, SAVED_GREEN);
            }
            frame.text(
                MARGIN,
                48,
                if edit.is_some() {
                    "EDIT"
                } else if reported.is_some() {
                    "LAST REPORTED"
                } else {
                    "NO MIDI REPORT"
                },
                1,
                SECONDARY,
            );
            let x = MARGIN + 12;
            let width = WIDTH - 2 * x;
            let at = |v| x + (width - 1) * usize::from(v) / 127;
            frame.rect(x, 112, width, 18, PANEL);
            if let Some(v) = value {
                let marker = at(v);
                frame.rect(x, 112, marker - x + 1, 18, PRESSED);
                frame.rect(marker, 109, 1, 24, PRIMARY);
            }
            for (v, caption) in [(38, "LOW"), (64, "MED."), (102, "HIGH")] {
                let tick = at(v);
                frame.rect(tick, 134, 1, 8, SECONDARY);
                frame.centered_text(tick, 148, caption, 2, SECONDARY);
            }
        }
    }
    footer(frame);
}

fn footer(frame: &mut Frame) {
    frame.rect(MARGIN, FOOTER, CONTENT, 1, BORDER);
    frame.centered_text(
        WIDTH / 2,
        FOOTER + 8,
        "MOVE TURN / LOOP OK / MOVE BACK",
        2,
        PRIMARY,
    );
}

fn row(frame: &mut Frame, y: usize, label: &str, active: bool) {
    frame.rect(
        MARGIN,
        y,
        CONTENT,
        ROW_HEIGHT,
        if active { PRESSED } else { PANEL },
    );
    frame.text(
        MARGIN + 10,
        y + 8,
        label,
        2,
        if active { BACKGROUND } else { PRIMARY },
    );
}
