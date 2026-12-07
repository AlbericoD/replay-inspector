#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
#![forbid(unsafe_code)]

mod report;

use gpui::{
    App, Application, Bounds, Context, Div, FocusHandle, FontWeight, KeyBinding, PathPromptOptions,
    Window, WindowBounds, WindowOptions, actions, div, prelude::*, px, rgb, size, uniform_list,
};
use report::{Row, ViewReport};

actions!(inspector, [OpenReplay]);

enum Screen {
    Welcome,
    Loading,
    Report(ViewReport),
    Error(&'static str),
}

struct Inspector {
    screen: Screen,
    picking: bool,
    focus: FocusHandle,
}

const INK: u32 = 0x182e37;
const MUTED: u32 = 0x526974;
const TEAL: u32 = 0x00695f;

impl Inspector {
    fn open(&mut self, cx: &mut Context<Self>) {
        if self.picking || matches!(self.screen, Screen::Loading) {
            return;
        }
        self.picking = true;
        let selection = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Open replay".into()),
        });
        cx.spawn(async move |view, cx| {
            let selected = selection.await;
            let path = view.update(cx, |view, cx| {
                view.picking = false;
                let path = match selected {
                    Ok(Ok(paths)) => paths.and_then(|mut files| files.pop()),
                    _ => {
                        view.screen = Screen::Error("The file picker could not open. Check your desktop session and try again.");
                        None
                    }
                };
                if path.is_some() { view.screen = Screen::Loading; }
                cx.notify();
                path
            });
            if let Ok(Some(path)) = path {
                let result = cx.background_executor().spawn(async move { report::read(&path) }).await;
                let _ = view.update(cx, |view, cx| {
                    view.screen = match result { Ok(report) => Screen::Report(report), Err(message) => Screen::Error(message) };
                    cx.notify();
                });
            }
        }).detach();
        cx.notify();
    }
}

fn heading(text: impl Into<gpui::SharedString>) -> Div {
    div()
        .text_3xl()
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

fn message(title: &'static str, body: &'static str) -> Div {
    div()
        .flex_1()
        .flex()
        .flex_col()
        .justify_center()
        .px_8()
        .gap_3()
        .child(heading(title))
        .child(div().text_color(rgb(MUTED)).child(body))
}

fn row(item: &Row) -> Div {
    let line = div()
        .w_full()
        .h_12()
        .px_5()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .border_b_1()
        .border_color(rgb(0xdde5e7));
    match item {
        Row::Section(label) => line
            .bg(rgb(0xe4eeed))
            .text_color(rgb(TEAL))
            .font_weight(FontWeight::SEMIBOLD)
            .child(label.clone()),
        Row::Entry(label, value) => line
            .bg(rgb(0xffffff))
            .child(label.clone())
            .child(div().text_color(rgb(MUTED)).child(value.clone())),
        Row::Empty(label) => line.bg(rgb(0xffffff)).text_color(rgb(MUTED)).child(*label),
    }
}

impl Render for Inspector {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let busy = self.picking || matches!(self.screen, Screen::Loading);
        let button = div()
            .id("open")
            .px_4()
            .py_2()
            .rounded_md()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(0xffffff))
            .bg(rgb(if busy { MUTED } else { TEAL }))
            .when(!busy, |b| {
                b.cursor_pointer()
                    .hover(|b| b.bg(rgb(0x00534c)))
                    .on_click(cx.listener(|view, _, _, cx| view.open(cx)))
            })
            .child("Open replay…");
        let bar = div()
            .flex()
            .items_center()
            .justify_between()
            .p_4()
            .px_8()
            .bg(rgb(0xffffff))
            .border_b_1()
            .border_color(rgb(0xdde5e7))
            .child(
                div()
                    .text_lg()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Replay Inspector"),
            )
            .child(button);
        let content = match &self.screen {
            Screen::Welcome => message(
                "Open a replay",
                "Choose a local Fortnite (.replay) or Heroes of the Storm (.StormReplay) recording.",
            ),
            Screen::Loading => message("Reading replay…", "Preparing the match report."),
            Screen::Error(text) => message("Couldn’t open this replay", text),
            Screen::Report(report) => div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .px_8()
                .py_5()
                .gap_2()
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(TEAL))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(report.game),
                )
                .child(heading(report.title.clone()))
                .child(
                    div()
                        .mb_3()
                        .text_color(rgb(MUTED))
                        .child(report.detail.clone()),
                )
                .child(
                    uniform_list(
                        "report-rows",
                        report.rows.len(),
                        cx.processor(|view, range: std::ops::Range<usize>, _, _| {
                            let Screen::Report(report) = &view.screen else {
                                return Vec::new();
                            };
                            range.map(|i| row(&report.rows[i])).collect()
                        }),
                    )
                    .w_full()
                    .flex_1()
                    .min_h_0(),
                ),
        };
        div()
            .track_focus(&self.focus)
            .on_action(cx.listener(|view, _: &OpenReplay, _, cx| view.open(cx)))
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0xf4f7f7))
            .text_color(rgb(INK))
            .child(bar)
            .child(content)
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        cx.bind_keys([KeyBinding::new("ctrl-o", OpenReplay, None)]);
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(860.), px(620.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(540.), px(360.))),
                ..Default::default()
            },
            |window, cx| {
                window.set_window_title("Replay Inspector");
                cx.new(|cx| {
                    let focus = cx.focus_handle();
                    window.focus(&focus);
                    Inspector {
                        screen: Screen::Welcome,
                        picking: false,
                        focus,
                    }
                })
            },
        )
        .expect("Could not create the Replay Inspector window");
        cx.activate(true);
    });
}
