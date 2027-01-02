// SPDX-License-Identifier: LicenseRef-MITNC-1.0
//! `bof3player-gui`: a window to browse and play the game's audio.
//!
//! It offers the terminal browser's features through the same library calls: `discover` and
//! `Library` open and list the game data, `Deck` plays it and `save` writes files. This module
//! holds the state and the key map; `view` draws it with `gpui`.

mod chooser;
mod icons;
mod load;
mod view;
mod widgets;

use std::cell::Cell;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    App, AppContext, Application, Bounds, Context, FocusHandle, Focusable, KeyDownEvent, Keystroke, Pixels, ScrollStrategy, TitlebarOptions, UniformListScrollHandle, Window, WindowBounds,
    WindowOptions, px, size,
};

use clap::Parser;

use crate::browser::{Browser, ExportController, ExportMenu, PAGE, Row, SEEK_STEP, Shortcut, VOLUME_STEP, is_animating, poll_finished, shortcut, tick_meters};
use crate::deck::Deck;
use crate::options::Global;
use crate::spectrum::Spectrum;
use bof3player::catalog::{Item, MediaType};
use bof3player::flags::{Flag, Flags};
use bof3player::player::Loop;
use bof3player::save::{ExportFormat, OggQuality};
use chooser::{Chooser, Target};
use load::{Failed, Loaded, Loading};

/// Levels fall this much per tick.
const METER_FALL: f32 = 0.02;
/// Bands of the spectrum analyzer.
const SPECTRUM_BANDS: usize = 64;
/// Pace of the window refresh.
const TICK: Duration = Duration::from_millis(16);

/// The window's command line: the same switches as the terminal player.
#[derive(Parser)]
#[command(name = "bof3player-gui", version, about = "Browse and play the audio of Breath of Fire III in a window")]
struct Cli {
    #[command(flatten)]
    global: Global,
}

/// Start the window. `args` are the command-line arguments without the program name.
pub fn main(args: Vec<OsString>) -> ExitCode {
    let cli = Cli::parse_from(std::iter::once(OsString::from("bof3player-gui")).chain(args));
    let global = cli.global;
    let failed = Rc::new(Cell::new(false));
    let opened = Rc::clone(&failed);
    let Some(application) = start() else { return ExitCode::FAILURE };
    application.with_assets(icons::Icons).run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1000.0), px(720.0)), cx);
        let options =
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), titlebar: Some(TitlebarOptions { title: Some("bof3player".into()), ..Default::default() }), ..Default::default() };
        let window = cx.open_window(options, |window, cx| {
            let gui = cx.new(|cx| Gui::new(global, cx));
            gui.read(cx).focus.focus(window);
            gui
        });
        match window {
            Ok(_) => cx.activate(true),
            Err(error) => {
                eprintln!("bof3player-gui: cannot open a window: {error}");
                opened.set(true);
                cx.quit();
            }
        }
    });
    if failed.get() { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}

/// Start the toolkit, or explain why it cannot start. The toolkit panics when the system gives it
/// no GPU context (it has no software renderer), so the panic is caught and reported as an error.
fn start() -> Option<Application> {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let started = std::panic::catch_unwind(Application::new);
    std::panic::set_hook(hook);
    started
        .map_err(|panic| {
            let reason = panic.downcast_ref::<String>().map(String::as_str).or_else(|| panic.downcast_ref::<&str>().copied()).unwrap_or("unknown error");
            eprintln!("bof3player-gui: cannot start the window: {reason}.\nCheck that a Vulkan graphics driver is installed and the display is reachable, or use bof3player-tui.");
        })
        .ok()
}

/// What the window shows in place of the list.
enum State {
    Loading(Loading),
    Failed(Failed),
    Ready { loaded: Loaded, browser: Browser },
}

/// A text field that takes the keyboard.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Filter,
    Path,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
enum GuiFlag {
    Loop = 1 << 0,
    PlayOn = 1 << 1,
    PlayableOnly = 1 << 2,
    ShowAllDupes = 1 << 3,
    Help = 1 << 4,
}

impl Flag for GuiFlag {
    type Bits = u8;

    fn bit(self) -> u8 {
        self as u8
    }
}

type GuiFlags = Flags<GuiFlag>;

const GUI_DEFAULT: GuiFlags = GuiFlags::from_bits(GuiFlag::Loop as u8 | GuiFlag::PlayOn as u8 | GuiFlag::PlayableOnly as u8);

struct Gui {
    state: State,
    /// The switches the window started with.
    global: Global,
    deck: Deck,
    /// Catalog index of the item the deck holds.
    current: Option<usize>,
    filter: String,
    /// Text of the path field.
    path: String,
    editing: Option<Field>,
    flags: GuiFlags,
    message: String,
    chooser: Option<Chooser>,
    export: ExportController,
    export_dir: PathBuf,
    meters: (f32, f32),
    spectrum: Spectrum,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
    /// The first and one past the last row drawn.
    visible: Rc<Cell<(usize, usize)>>,
    seek_bounds: Rc<Cell<Bounds<Pixels>>>,
    volume_bounds: Rc<Cell<Bounds<Pixels>>>,
}

impl Gui {
    fn new(global: Global, cx: &mut Context<Self>) -> Self {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                if this.update(cx, |gui, cx| gui.tick(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
        Self {
            state: State::Loading(Loading::start(global.dir.as_deref(), global.names.as_deref())),
            deck: Deck::new(global.mute),
            current: None,
            filter: String::new(),
            path: global.dir.as_ref().map(|path| path.display().to_string()).unwrap_or_default(),
            editing: None,
            flags: GUI_DEFAULT,
            message: String::new(),
            chooser: None,
            export: ExportController::default(),
            export_dir: global.export_dir.clone(),
            global,
            meters: (0.0, 0.0),
            spectrum: Spectrum::new(SPECTRUM_BANDS),
            focus: cx.focus_handle(),
            scroll: UniformListScrollHandle::new(),
            visible: Rc::default(),
            seek_bounds: Rc::default(),
            volume_bounds: Rc::default(),
        }
    }

    /// Advance what moves without input, and redraw while something does.
    fn tick(&mut self, cx: &mut Context<Self>) {
        let busy = matches!(self.state, State::Loading(_)) || self.export.is_running();
        self.poll_loading();
        if let Some(error) = tick_meters(&self.deck, &mut self.meters, &mut self.spectrum, METER_FALL) {
            self.message = format!("Audio output error: {error}. Check the output device.");
        }
        if let Some(message) = self.export.step() {
            self.message = message;
        }
        if poll_finished(&self.deck, &mut self.current, self.flags.has(GuiFlag::PlayOn)) {
            self.step_item(true);
        }
        if busy || is_animating(&self.deck, self.meters, &self.spectrum, self.export.is_running()) {
            cx.notify();
        }
    }

    fn open(&mut self) {
        self.deck.unload();
        self.current = None;
        let path = self.path.trim();
        let hint = (!path.is_empty()).then(|| PathBuf::from(path));
        self.state = State::Loading(Loading::start(hint.as_deref(), self.global.names.as_deref()));
    }

    fn poll_loading(&mut self) {
        let State::Loading(loading) = &self.state else { return };
        let Some(result) = loading.poll() else { return };
        self.state = match result {
            Ok(loaded) => {
                self.path = loaded.path.display().to_string();
                if let Some(notice) = &loaded.notice {
                    self.message.clone_from(notice);
                }
                let mut browser = Browser::new(std::sync::Arc::clone(&loaded.library), true);
                browser.query.clone_from(&self.filter);
                browser.playable_only = self.flags.has(GuiFlag::PlayableOnly);
                browser.show_all_dupes = self.flags.has(GuiFlag::ShowAllDupes);
                browser.rebuild();
                State::Ready { loaded, browser }
            }
            Err(failed) => {
                if self.chooser.is_none() {
                    self.browse_for(Target::Data);
                }
                State::Failed(failed)
            }
        };
    }

    /// Rebuild the rows and keep the selection on the same row when it is still listed.
    fn rebuild(&mut self) {
        let State::Ready { browser, .. } = &mut self.state else { return };
        browser.query.clone_from(&self.filter);
        browser.playable_only = self.flags.has(GuiFlag::PlayableOnly);
        browser.show_all_dupes = self.flags.has(GuiFlag::ShowAllDupes);
        browser.rebuild();
        self.reveal();
    }

    fn selected_row(&self) -> Option<&Row> {
        match &self.state {
            State::Ready { browser, .. } => browser.selected_row(),
            _ => None,
        }
    }

    fn selected_item(&self) -> Option<usize> {
        match &self.state {
            State::Ready { browser, .. } => browser.selected_item(),
            _ => None,
        }
    }

    fn item_ref(&self, index: usize) -> Option<&Item> {
        match &self.state {
            State::Ready { browser, .. } => Some(browser.item(index)),
            _ => None,
        }
    }

    /// Scroll just far enough to show the selected row.
    fn reveal(&self) {
        let State::Ready { browser, .. } = &self.state else { return };
        let (first, end) = self.visible.get();
        let at = browser.selected();
        if at <= first {
            self.scroll.scroll_to_item_strict(at, ScrollStrategy::Top);
        } else if at + 1 >= end {
            self.scroll.scroll_to_item_strict(at, ScrollStrategy::Bottom);
        }
    }

    fn select(&mut self, index: usize) {
        if let State::Ready { browser, .. } = &mut self.state {
            browser.select(index);
        }
        self.reveal();
    }

    fn move_by(&mut self, delta: isize) {
        if let State::Ready { browser, .. } = &mut self.state {
            browser.move_by(delta);
        }
        self.reveal();
    }

    fn toggle(&mut self, open: Option<bool>) {
        if let State::Ready { browser, .. } = &mut self.state {
            browser.toggle(open);
        }
        self.reveal();
    }

    /// Close the selected group, or move to the group an item sits in.
    fn collapse_or_parent(&mut self) {
        if let State::Ready { browser, .. } = &mut self.state {
            browser.collapse_or_parent();
        }
        self.reveal();
    }

    fn activate(&mut self) {
        match self.selected_row().cloned() {
            Some(Row::Item { index, .. }) => self.play(index),
            Some(_) => self.toggle(None),
            None => {}
        }
    }

    fn play(&mut self, index: usize) {
        let State::Ready { browser, .. } = &self.state else { return };
        match browser.start(index, self.global.player_options(), self.flags.has(GuiFlag::Loop), &self.deck, &mut self.current) {
            Ok(_) => self.message.clear(),
            Err(error) => self.message = format!("{error} Pick another item."),
        }
    }

    fn toggle_pause(&mut self) {
        if self.deck.is_loaded() {
            self.deck.set_paused(!self.deck.paused());
        } else if let Some(index) = self.selected_item() {
            self.play(index);
        }
    }

    fn stop(&mut self) {
        self.deck.unload();
        self.current = None;
    }

    /// Play the next or previous playable item after or before the playing one.
    fn step_item(&mut self, forward: bool) {
        let State::Ready { browser, .. } = &mut self.state else { return };
        match browser.step_playable(self.current, forward) {
            Some(index) => {
                self.reveal();
                self.play(index);
            }
            None if forward => self.stop(),
            None => self.message = "This is the first item.".to_string(),
        }
    }

    fn toggle_loop(&mut self) {
        self.flags.flip(GuiFlag::Loop);
        self.deck.set_loop(if self.flags.has(GuiFlag::Loop) { Loop::Forever } else { Loop::Off });
    }

    fn seek_to(&mut self, fraction: f32) {
        let (_, duration) = self.deck.times();
        if duration > 0.0 {
            self.deck.seek(duration * f64::from(fraction));
        }
    }

    fn seek_by(&mut self, delta: f64) {
        let (position, duration) = self.deck.times();
        if duration > 0.0 {
            self.deck.seek((position + delta).clamp(0.0, duration));
        }
    }

    fn start_save(&mut self, format: ExportFormat, loops: Option<u32>, quality: OggQuality) {
        let State::Ready { browser, .. } = &self.state else { return };
        let Some(index) = browser.selected_item() else { return };
        let fade = self.global.fade.unwrap_or(10.0);
        self.message = self.export.start_save(browser.library(), browser.item(index), self.global.player_options(), &self.export_dir, crate::browser::SaveRequest { fade, format, loops, quality });
    }

    fn export_native(&mut self, sequence: bool) {
        let State::Ready { browser, .. } = &self.state else { return };
        let Some(index) = browser.selected_item() else { return };
        self.message = self.export.export_native(browser.library(), browser.item(index), &self.export_dir, sequence);
    }

    fn open_export(&mut self) {
        let State::Ready { browser, .. } = &self.state else { return };
        let Some(index) = browser.selected_item() else {
            self.message = "Select an item to export.".to_string();
            return;
        };
        match self.export.open(index, browser.item(index), &self.export_dir, self.global.loops) {
            Ok(()) => self.flags.clear(GuiFlag::Help),
            Err(error) => self.message = error.to_string(),
        }
    }

    fn choose_export(&mut self) {
        let State::Ready { browser, .. } = &self.state else { return };
        let fade = self.global.fade.unwrap_or(10.0);
        self.message = self.export.choose(browser.library(), self.global.player_options(), &self.export_dir, fade);
    }

    fn export_key(&mut self, name: &str) {
        match name {
            "escape" | "q" => self.message = self.export.cancel_menu(),
            "enter" => self.choose_export(),
            "f" => self.browse_for(Target::Export),
            "j" | "down" => self.export.move_by(1),
            "k" | "up" => self.export.move_by(-1),
            "]" => self.export.change_loops(1),
            "[" => self.export.change_loops(-1),
            "+" | "=" => self.export.change_quality(1),
            "-" => self.export.change_quality(-1),
            _ => {}
        }
    }

    /// The key map. While a text field has the keyboard, keys type into it.
    fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let command = keystroke.modifiers.control || keystroke.modifiers.platform;
        let name = key_name(keystroke);
        // Keep the platform copy chord separate from the terminal interrupt.
        if keystroke.modifiers.platform && name == "c" {
            return;
        }
        let action = name.parse::<char>().ok().and_then(|key| shortcut(key, command));
        if command && action == Some(Shortcut::Quit) {
            cx.quit();
        } else if let Some(field) = self.editing {
            self.edit_key(field, keystroke, command, cx);
        } else if self.chooser.is_some() {
            self.chooser_key(name);
        } else if self.flags.has(GuiFlag::Help) {
            self.flags.clear(GuiFlag::Help);
        } else if self.export.menu().is_some() {
            self.export_key(name);
        } else if let Some(action) = action {
            match action {
                Shortcut::Quit => cx.quit(),
                Shortcut::Search => self.editing = Some(Field::Filter),
                Shortcut::Mute => self.deck.set_muted(!self.deck.muted()),
                Shortcut::Repeat => self.toggle_loop(),
                Shortcut::ExportFolder => self.browse_for(Target::Export),
            }
        } else if command || !self.browse_key(name) {
            return;
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn edit_key(&mut self, field: Field, keystroke: &Keystroke, command: bool, cx: &mut Context<Self>) {
        let text = match field {
            Field::Filter => &mut self.filter,
            Field::Path => &mut self.path,
        };
        match keystroke.key.as_str() {
            "escape" => {
                if field == Field::Filter {
                    text.clear();
                }
                self.editing = None;
            }
            "enter" => {
                self.editing = None;
                if field == Field::Path {
                    self.open();
                }
            }
            "backspace" => {
                text.pop();
            }
            "down" => self.move_by(1),
            "up" => self.move_by(-1),
            "v" if command => {
                if let Some(pasted) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    text.push_str(pasted.lines().next().unwrap_or_default());
                }
            }
            _ if !command => {
                if let Some(typed) = keystroke.key_char.as_deref().filter(|typed| !typed.chars().any(char::is_control)) {
                    text.push_str(typed);
                }
            }
            _ => {}
        }
        if field == Field::Filter {
            self.rebuild();
        }
    }

    /// The browser's keys, as in the terminal browser. Returns whether the key was used.
    fn browse_key(&mut self, name: &str) -> bool {
        match name {
            "D" => {
                self.flags.flip(GuiFlag::ShowAllDupes);
                self.rebuild();
                self.message = if self.flags.has(GuiFlag::ShowAllDupes) { "Show all duplicates".to_string() } else { "Group duplicates".to_string() };
                return true;
            }
            "j" | "down" => self.move_by(1),
            "k" | "up" => self.move_by(-1),
            "pagedown" | "d" => self.move_by(PAGE),
            "pageup" | "u" => self.move_by(-PAGE),
            "g" | "home" => self.select(0),
            "G" | "end" => self.select(usize::MAX),
            "l" | "right" => self.toggle(Some(true)),
            "h" | "left" => self.collapse_or_parent(),
            "enter" => self.activate(),
            "space" => self.toggle_pause(),
            "e" => self.open_export(),
            "w" => self.start_save(ExportFormat::Wav, None, OggQuality::Normal),
            "x" => self.export_native(false),
            "X" => self.export_native(true),
            "s" => self.stop(),
            "]" => self.seek_by(SEEK_STEP),
            "[" => self.seek_by(-SEEK_STEP),
            "+" | "=" => self.deck.set_volume(self.deck.volume() + VOLUME_STEP),
            "-" => self.deck.set_volume(self.deck.volume() - VOLUME_STEP),
            "c" => self.flags.flip(GuiFlag::PlayOn),
            "n" | ">" => self.step_item(true),
            "N" | "<" | "b" => self.step_item(false),
            "a" => {
                self.flags.flip(GuiFlag::PlayableOnly);
                self.rebuild();
            }
            "escape" => {
                if let Some(message) = self.export.cancel_running() {
                    self.message = message;
                } else if !self.filter.is_empty() {
                    self.filter.clear();
                    self.rebuild();
                } else {
                    self.stop();
                }
            }
            "?" => self.flags.set(GuiFlag::Help),
            _ => return false,
        }
        true
    }
}

/// The type and family of an item, for the now-playing line.
fn describe(item: &Item) -> String {
    let media_type = match item.media_type {
        MediaType::Music => "Music",
        MediaType::Sample => "Sound effect",
        MediaType::Xa => "XA",
        MediaType::Cdda => "CD audio",
        MediaType::Bank => "Sound bank",
    };
    format!("{media_type} / {}", item.family)
}

/// The name a key map matches: the typed character, else the key's name.
fn key_name(keystroke: &Keystroke) -> &str {
    let command = keystroke.modifiers.control || keystroke.modifiers.platform;
    keystroke.key_char.as_deref().filter(|typed| !command && !typed.is_empty() && typed.chars().all(|c| !c.is_control() && !c.is_whitespace())).unwrap_or(&keystroke.key)
}

impl Focusable for Gui {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
