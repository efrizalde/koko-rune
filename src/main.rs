//! Koko on Rune — R0 spike shell.
//! Window opens, Geist loads, `-- --snap out.png --scene seeded`
//! renders headless for parity capture. Surfaces land per
//! docs/rune-port.md (R1 sidebar, R2 transcript/composer, ...).

#![forbid(unsafe_code)]
#![cfg_attr(windows, windows_subsystem = "windows")]

use rune::tok::{self, type_};
use rune::{AppSpec, Cx, El, col, el, row, text};

#[derive(Default)]
struct State {
    dark: bool,
    selected: usize,
}

const THREADS: &[&str] = &[
    "New chat",
    "koko-v2 migration",
    "parity pass",
    "release notes",
];

fn view(s: &State, _: &mut Cx<State>) -> El {
    let t = tok::theme(s.dark);
    let mut sidebar = col()
        .key("sidebar")
        .size(260.0, 820.0)
        .gap(4.0)
        .fill(t.bg)
        .child(text("Koko").font(type_::TITLE).color(t.text))
        .child(text("This computer").font(type_::BODY).color(t.text));
    for (i, name) in THREADS.iter().enumerate() {
        let label = text(*name).font(type_::BODY).color(t.text);
        let item = el()
            .key(format!("thread-{i}"))
            .size(244.0, 32.0)
            .radius(8.0)
            .fill(if i == s.selected { t.control_off } else { t.bg })
            .on_press(move |s: &mut State| s.selected = i)
            .child(label);
        sidebar = sidebar.child(item);
    }
    let content = col()
        .key("content")
        .size(1020.0, 820.0)
        .gap(16.0)
        .fill(t.bg)
        .child(text(THREADS[s.selected]).font(type_::TITLE).color(t.text))
        .child(
            text("Ask anything, @ to mention, / for commands")
                .font(type_::BODY)
                .color(t.text),
        );
    row()
        .w_full()
        .h_full()
        .fill(t.bg)
        .child(sidebar)
        .child(content)
}

fn main() {
    rune::run(AppSpec::<State> {
        scenes: &[
            ("seeded", |s: &mut State| s.selected = 1),
            ("seeded-dark", |s: &mut State| {
                s.selected = 1;
                s.dark = true;
            }),
        ],
        fonts: &[
            include_bytes!("../assets/fonts/Geist-Regular.ttf"),
            include_bytes!("../assets/fonts/Geist-Medium.ttf"),
            include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
            include_bytes!("../assets/fonts/Geist-Bold.ttf"),
            include_bytes!("../assets/fonts/GeistMono-Regular.ttf"),
        ],
        families: ("Geist", "Geist Mono"),
        ..AppSpec::new("Koko", (1280.0, 820.0), State::default, view)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    #[test]
    fn shell_renders_and_thread_selects() {
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut rt = Runtime::new(State::default(), view, (1280.0, 820.0), env);
        rt.frame(0.0);
        let (x, y) = rt.find("thread-2").expect("thread row present");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.selected, 2);
    }
}
