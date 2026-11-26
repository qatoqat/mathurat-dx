use dioxus::prelude::*;

mod data;
mod daytime;
mod prefs;
use daytime::{Override, VerseText};
use prefs::{Settings, Theme};
use data::ITEMS;

pub struct Item {
    pub title: &'static str,
    pub repeat: u32,
    pub verses: &'static [Verse],
}

pub struct Verse {
    pub num: u32,
    pub text: &'static str,
}

const CSS: Asset = asset!("/assets/style.css");
const FONT: Asset = asset!("/assets/hafs.ttf");

#[derive(Routable, Clone, PartialEq)]
enum Route {
    #[route("/")]
    Home {},
    #[route("/:n")]
    Reader { n: usize },
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_context_provider(|| Signal::new(vec![0u32; ITEMS.len()]));
    use_context_provider(|| Override(Signal::new(Override::load())));
    let theme = use_context_provider(|| Signal::new(Theme::load()));
    use_effect(move || theme().apply());
    rsx! {
        document::Stylesheet { href: CSS }
        document::Style { "@font-face {{ font-family: Hafs; src: url({FONT}); font-display: block; }}" }
        Router::<Route> {}
    }
}

#[component]
fn Home() -> Element {
    rsx! { Reader { n: 1 } }
}

#[component]
fn Reader(n: usize) -> Element {
    let n = n.clamp(1, ITEMS.len());
    let item = &ITEMS[n - 1];
    let mut index_open = use_signal(|| false);
    let mut touch = use_signal(|| None::<(f64, f64, f64)>);
    let nav = navigator();
    let go = move |to: usize| {
        if (1..=ITEMS.len()).contains(&to) {
            nav.push(Route::Reader { n: to });
        }
    };

    rsx! {
        div {
            class: "app",
            tabindex: 0,
            onmounted: move |e| async move { _ = e.set_focus(true).await },
            onkeydown: move |e| match e.key() {
                Key::ArrowLeft => go(n + 1),
                Key::ArrowRight => go(n - 1),
                Key::Escape => index_open.set(false),
                _ => {}
            },
            ontouchstart: move |e| {
                let t = e.touches();
                touch.set(match (&t[..], index_open()) {
                    ([one], false) => {
                        let p = one.client_coordinates();
                        Some((p.x, p.y, js_sys::Date::now()))
                    }
                    _ => None,
                });
            },
            ontouchcancel: move |_| touch.set(None),
            ontouchend: move |e| {
                let Some((x, y, t)) = touch.take() else { return };
                let Some(end) = e.touches_changed().first().map(|p| p.client_coordinates()) else { return };
                let (dx, dy) = (end.x - x, end.y - y);
                if dx.abs() > 60.0 && dx.abs() > 2.0 * dy.abs() && js_sys::Date::now() - t < 800.0 {
                    go(if dx > 0.0 { n + 1 } else { n - 1 });
                }
            },
            header { "{item.title}" }
            main {
                for v in item.verses {
                    p { class: "verse",
                        VerseText { text: v.text }
                        if v.num > 0 { "\u{a0}{arabic_digits(v.num)}" }
                    }
                }
            }
            if item.repeat > 0 {
                Counter { n, max: item.repeat }
            }
            nav {
                button { title: "Next", disabled: n == ITEMS.len(), onclick: move |_| go(n + 1), "‹" }
                button { class: "pos", title: "Contents", onclick: move |_| index_open.set(true), "{n} / {ITEMS.len()}" }
                button { title: "Previous", disabled: n == 1, onclick: move |_| go(n - 1), "›" }
            }
            Settings {}
            if index_open() {
                div { class: "backdrop", onclick: move |_| index_open.set(false),
                    ol { class: "index", onclick: |e| e.stop_propagation(),
                        li { class: "heading", "Al-Ma'thurat" }
                        for (i, it) in ITEMS.iter().enumerate() {
                            li {
                                button {
                                    class: if i + 1 == n { "current" },
                                    onmounted: move |e| async move {
                                        if i + 1 == n {
                                            _ = e.scroll_to(ScrollBehavior::Instant).await;
                                        }
                                    },
                                    onclick: move |_| {
                                        index_open.set(false);
                                        go(i + 1);
                                    },
                                    "{it.title}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn Counter(n: usize, max: u32) -> Element {
    let mut counts = use_context::<Signal<Vec<u32>>>();
    let count = counts.read()[n - 1];
    rsx! {
        div { class: "counter",
            button { onclick: move |_| counts.write()[n - 1] = count.saturating_sub(1), "−" }
            span { "{count} / {max}" }
            button { onclick: move |_| counts.write()[n - 1] = (count + 1).min(max), "+" }
        }
    }
}

fn arabic_digits(n: u32) -> String {
    n.to_string()
        .chars()
        .map(|c| char::from_u32(c as u32 - '0' as u32 + 0x660).unwrap())
        .collect()
}
