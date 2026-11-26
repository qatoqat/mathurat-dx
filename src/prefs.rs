use dioxus::prelude::*;

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub fn load(key: &str) -> Option<String> {
    storage()?.get_item(key).ok()?
}

pub fn save(key: &str, value: Option<&str>) {
    if let Some(s) = storage() {
        _ = match value {
            Some(v) => s.set_item(key, v),
            None => s.remove_item(key),
        };
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Theme {
    System,
    Light,
    Dark,
    Sepia,
}

impl Theme {
    const ALL: [Theme; 4] = [Theme::System, Theme::Light, Theme::Dark, Theme::Sepia];

    fn name(self) -> &'static str {
        match self {
            Theme::System => "system",
            Theme::Light => "light",
            Theme::Dark => "dark",
            Theme::Sepia => "sepia",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Theme::System => "System",
            Theme::Light => "Light",
            Theme::Dark => "Dark",
            Theme::Sepia => "Sepia",
        }
    }

    pub fn load() -> Self {
        let saved = load("theme");
        Self::ALL.into_iter().find(|t| Some(t.name()) == saved.as_deref()).unwrap_or(Theme::System)
    }

    pub fn apply(self) {
        let root = web_sys::window().and_then(|w| w.document()).and_then(|d| d.document_element());
        if let Some(root) = root {
            _ = root.set_attribute("data-theme", self.name());
        }
        save("theme", (self != Theme::System).then_some(self.name()));
    }
}

#[component]
pub fn Settings() -> Element {
    let mut theme = use_context::<Signal<Theme>>();
    let mut open = use_signal(|| false);
    rsx! {
        button {
            class: "settings-btn",
            "aria-label": "Settings",
            "data-tip": "Settings",
            onclick: move |_| open.toggle(),
            "⚙"
        }
        if open() {
            div { class: "popover-shade", onclick: move |_| open.set(false) }
            div { class: "popover", role: "dialog",
                div { class: "popover-title", "Theme" }
                for t in Theme::ALL {
                    button {
                        class: if theme() == t { "choice on" } else { "choice" },
                        onclick: move |_| theme.set(t),
                        span { class: "swatch {t.name()}" }
                        "{t.label()}"
                    }
                }
            }
        }
    }
}
