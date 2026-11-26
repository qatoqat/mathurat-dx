use dioxus::prelude::*;

use crate::prefs;

/// Morning wording and its evening counterpart.
const PAIRS: &[(&str, &str)] = &[
    ("أَصۡبَحۡنَا", "أَمۡسَيۡنَا"),
    ("وَأَصۡبَحَ", "وَأَمۡسَى"),
    ("أَصۡبَحَ", "أَمۡسَىٰ"),
    ("أَصۡبَحۡتُ", "أَمۡسَيۡتُ"),
    ("\u{671}\u{644}\u{646}\u{651}\u{64f}\u{634}\u{64f}\u{648}\u{631}\u{64f}", "ٱلۡمَصِيرُ"),
];

/// Manual morning/evening choice shared by every page; `None` follows the clock.
#[derive(Clone, Copy)]
pub struct Override(pub Signal<Option<bool>>);

impl Override {
    /// Restores a saved choice unless the clock has caught up with it.
    pub fn load() -> Option<bool> {
        let saved = prefs::load("daytime").map(|v| v == "evening");
        saved.filter(|&e| e != evening_now())
    }
}

/// Evening from 15:00 until 04:00 local time.
fn evening_now() -> bool {
    let hour = js_sys::Date::new_0().get_hours();
    !(4..15).contains(&hour)
}

fn set(mut pinned: Signal<Option<bool>>, evening: bool) {
    let choice = (evening != evening_now()).then_some(evening);
    pinned.set(choice);
    prefs::save("daytime", choice.map(|e| if e { "evening" } else { "morning" }));
}

#[component]
pub fn VerseText(text: &'static str) -> Element {
    let Override(pinned) = use_context();
    if !PAIRS.iter().any(|(m, _)| text.split(' ').any(|w| w == *m)) {
        return rsx! { "{text}" };
    }
    let evening = pinned().unwrap_or_else(evening_now);
    let tip = if evening { "Evening wording · tap for morning" } else { "Morning wording · tap for evening" };
    rsx! {
        for (i, word) in text.split(' ').enumerate() {
            if i > 0 { " " }
            if let Some(&(morning, night)) = PAIRS.iter().find(|(m, _)| *m == word) {
                button {
                    class: "daytime",
                    "aria-label": tip,
                    "data-tip": tip,
                    onclick: move |_| set(pinned, !evening),
                    if evening { "{night}" } else { "{morning}" }
                }
            } else {
                "{word}"
            }
        }
    }
}
