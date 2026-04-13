use std::cell::RefCell;
use std::collections::VecDeque;
use std::io::BufReader;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::Duration;

use gtk::glib;
use gtk::prelude::*;
use gtk4 as gtk;

use crate::game::{
    Action, AnimationEvent, CellPulseStyle, Game, GameConfig, ManagedAssetView, PlayerType,
    PropertyCardView, SpaceCardView, TradeAssetOption, TradeProposal, random_seed,
};

// ── Audio engine (dedicated thread) ──────────────────────────────────────────

struct AudioEngine {
    sender: mpsc::Sender<String>,
}

impl AudioEngine {
    fn new() -> Option<Self> {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("sounds");
        let (tx, rx) = mpsc::channel::<String>();

        std::thread::spawn(move || {
            let Ok((_stream, handle)) = rodio::OutputStream::try_default() else {
                eprintln!("Audio: no se pudo iniciar el dispositivo de salida");
                return;
            };
            while let Ok(name) = rx.recv() {
                let path = base.join(&name);
                let Ok(file) = std::fs::File::open(&path) else {
                    continue;
                };
                let Ok(source) = rodio::Decoder::new(BufReader::new(file)) else {
                    continue;
                };
                if let Ok(sink) = rodio::Sink::try_new(&handle) {
                    sink.set_volume(0.75);
                    sink.append(source);
                    sink.detach();
                }
            }
        });

        Some(Self { sender: tx })
    }

    fn play(&self, file_name: &str) {
        let _ = self.sender.send(file_name.to_string());
    }
}

// ── State structs ────────────────────────────────────────────────────────────

struct AppWidgets {
    window: gtk::ApplicationWindow,
    status_label: gtk::Label,
    turn_label: gtk::Label,
    bank_label: gtk::Label,
    auction_label: gtk::Label,
    players_box: gtk::Box,
    assets_box: gtk::Box,
    board_cells: Vec<gtk::Box>,
    board_token_boxes: Vec<gtk::Box>,
    board_labels: Vec<gtk::Label>,
    center_card_box: gtk::Box,
    log_buffer: gtk::TextBuffer,
    log_view: gtk::TextView,
    human_spin: gtk::SpinButton,
    ai_spin: gtk::SpinButton,
    dice_left_label: gtk::Label,
    dice_right_label: gtk::Label,
    roll_button: gtk::Button,
    buy_button: gtk::Button,
    skip_button: gtk::Button,
    end_turn_button: gtk::Button,
    pay_jail_button: gtk::Button,
    use_card_button: gtk::Button,
    trade_button: gtk::Button,
    bid_10_button: gtk::Button,
    bid_50_button: gtk::Button,
    bid_100_button: gtk::Button,
    auction_pass_button: gtk::Button,
}

struct PresentationState {
    token_positions: Vec<usize>,
    dice_display: Option<(u8, u8)>,
    animating: bool,
    animation_queue: VecDeque<AnimationEvent>,
    last_log: String,
    selected_cell: Option<usize>,
}

struct AppState {
    game: RefCell<Game>,
    presentation: RefCell<PresentationState>,
    audio: Option<AudioEngine>,
    widgets: AppWidgets,
}

type SharedState = Rc<AppState>;

// ── Entry point ──────────────────────────────────────────────────────────────

pub fn run() {
    let app = gtk::Application::builder()
        .application_id("io.github.copilot.monorust")
        .build();
    app.connect_activate(build_ui);
    app.run();
}

// ── UI construction ──────────────────────────────────────────────────────────

fn build_ui(app: &gtk::Application) {
    install_css();

    // ── Top bar ──
    let top_bar = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    top_bar.add_css_class("top-bar");
    top_bar.set_margin_start(8);
    top_bar.set_margin_end(8);
    top_bar.set_margin_top(4);
    top_bar.set_margin_bottom(4);

    let logo_label = gtk::Label::new(Some("🎩 MONORUST"));
    logo_label.add_css_class("app-logo");

    let turn_label = gtk::Label::new(None);
    turn_label.add_css_class("turn-banner");
    turn_label.set_xalign(0.0);
    turn_label.set_hexpand(true);

    let (dice_panel, dice_left_label, dice_right_label) = build_dice_panel();

    let human_spin = gtk::SpinButton::with_range(1.0, 4.0, 1.0);
    human_spin.set_value(1.0);
    let ai_spin = gtk::SpinButton::with_range(0.0, 3.0, 1.0);
    ai_spin.set_value(2.0);

    let humans_lbl = gtk::Label::new(Some("👤"));
    humans_lbl.set_tooltip_text(Some("Jugadores humanos"));
    let ai_lbl = gtk::Label::new(Some("🤖"));
    ai_lbl.set_tooltip_text(Some("Jugadores IA"));
    let new_game_button = gtk::Button::with_label("🔄 Nueva partida");
    new_game_button.add_css_class("new-game-btn");

    top_bar.append(&logo_label);
    top_bar.append(&turn_label);
    top_bar.append(&dice_panel);
    top_bar.append(&humans_lbl);
    top_bar.append(&human_spin);
    top_bar.append(&ai_lbl);
    top_bar.append(&ai_spin);
    top_bar.append(&new_game_button);

    // ── Status bar ──
    let status_bar = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    status_bar.set_margin_start(8);
    status_bar.set_margin_end(8);

    let status_label = gtk::Label::new(None);
    status_label.set_xalign(0.0);
    status_label.set_wrap(true);
    status_label.set_hexpand(true);
    status_label.add_css_class("status-text");

    let bank_label = gtk::Label::new(None);
    bank_label.set_xalign(1.0);
    bank_label.add_css_class("bank-text");

    status_bar.append(&status_label);
    status_bar.append(&bank_label);

    // ── Main content: board + sidebar ──
    let content = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    content.set_hexpand(true);
    content.set_vexpand(true);

    let (board_widget, board_cells, board_token_boxes, board_labels, center_card_box) =
        build_board();
    content.append(&board_widget);

    // ── Right sidebar ──
    let sidebar = gtk::Box::new(gtk::Orientation::Vertical, 4);
    sidebar.add_css_class("sidebar");
    sidebar.set_size_request(380, -1);
    sidebar.set_margin_top(4);
    sidebar.set_margin_end(4);
    sidebar.set_margin_bottom(4);

    // Players
    let section_players = section_title("👥 Jugadores");
    sidebar.append(&section_players);
    let players_box = gtk::Box::new(gtk::Orientation::Vertical, 3);
    let players_scroll = gtk::ScrolledWindow::new();
    players_scroll.set_min_content_height(80);
    players_scroll.set_vexpand(false);
    players_scroll.set_child(Some(&players_box));
    sidebar.append(&players_scroll);

    // Actions
    let section_actions = section_title("🎲 Acciones");
    sidebar.append(&section_actions);

    let actions_grid = gtk::Grid::new();
    actions_grid.set_row_spacing(3);
    actions_grid.set_column_spacing(3);
    actions_grid.set_column_homogeneous(true);
    actions_grid.set_margin_start(4);
    actions_grid.set_margin_end(4);

    let roll_button = styled_button("🎲 Lanzar", "action-btn", "action-roll");
    let buy_button = styled_button("💰 Comprar", "action-btn", "action-buy");
    let skip_button = styled_button("⏭ Pasar", "action-btn", "");
    let end_turn_button = styled_button("✅ Fin turno", "action-btn", "action-end");
    let pay_jail_button = styled_button("💵 Fianza", "action-btn", "");
    let use_card_button = styled_button("🃏 Carta", "action-btn", "");
    let trade_button = styled_button("🤝 Negociar", "action-btn", "action-trade");

    actions_grid.attach(&roll_button, 0, 0, 1, 1);
    actions_grid.attach(&buy_button, 1, 0, 1, 1);
    actions_grid.attach(&skip_button, 2, 0, 1, 1);
    actions_grid.attach(&end_turn_button, 3, 0, 1, 1);
    actions_grid.attach(&pay_jail_button, 0, 1, 1, 1);
    actions_grid.attach(&use_card_button, 1, 1, 1, 1);
    actions_grid.attach(&trade_button, 2, 1, 2, 1);
    sidebar.append(&actions_grid);

    // Auction
    let section_auction = section_title("🔨 Subasta");
    sidebar.append(&section_auction);

    let auction_label = gtk::Label::new(Some("Sin subasta activa."));
    auction_label.set_xalign(0.0);
    auction_label.set_wrap(true);
    auction_label.set_margin_start(8);
    auction_label.add_css_class("auction-text");
    sidebar.append(&auction_label);

    let auction_row = gtk::Box::new(gtk::Orientation::Horizontal, 3);
    auction_row.set_margin_start(4);
    auction_row.set_margin_end(4);
    auction_row.set_homogeneous(true);
    let bid_10_button = styled_button("+$10", "bid-btn", "");
    let bid_50_button = styled_button("+$50", "bid-btn", "");
    let bid_100_button = styled_button("+$100", "bid-btn", "");
    let auction_pass_button = styled_button("Pasar", "bid-btn", "bid-pass");
    auction_row.append(&bid_10_button);
    auction_row.append(&bid_50_button);
    auction_row.append(&bid_100_button);
    auction_row.append(&auction_pass_button);
    sidebar.append(&auction_row);

    // Properties
    let section_props = section_title("🏠 Propiedades");
    sidebar.append(&section_props);
    let assets_box = gtk::Box::new(gtk::Orientation::Vertical, 3);
    let assets_scroll = gtk::ScrolledWindow::new();
    assets_scroll.set_min_content_height(80);
    assets_scroll.set_vexpand(true);
    assets_scroll.set_child(Some(&assets_box));
    sidebar.append(&assets_scroll);

    // Log
    let section_log = section_title("📜 Registro");
    sidebar.append(&section_log);
    let log_view = gtk::TextView::new();
    log_view.set_editable(false);
    log_view.set_cursor_visible(false);
    log_view.set_wrap_mode(gtk::WrapMode::WordChar);
    log_view.add_css_class("log-text");
    let log_buffer = log_view.buffer();
    let log_scroll = gtk::ScrolledWindow::new();
    log_scroll.set_min_content_height(100);
    log_scroll.set_vexpand(true);
    log_scroll.set_child(Some(&log_view));
    sidebar.append(&log_scroll);

    let sidebar_scroll = gtk::ScrolledWindow::new();
    sidebar_scroll.set_min_content_width(390);
    sidebar_scroll.set_vexpand(true);
    sidebar_scroll.set_hscrollbar_policy(gtk::PolicyType::Never);
    sidebar_scroll.set_child(Some(&sidebar));
    content.append(&sidebar_scroll);

    // ── Root ──
    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    root.append(&top_bar);
    root.append(&status_bar);
    root.append(&content);

    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Monorust — Monopoly en Rust + GTK4")
        .default_width(1440)
        .default_height(820)
        .child(&root)
        .build();

    // ── State init ──
    let initial_game = Game::new(GameConfig::default(), random_seed());
    let initial_positions = initial_game
        .view()
        .tokens
        .iter()
        .map(|t| t.position)
        .collect();

    let state = Rc::new(AppState {
        game: RefCell::new(initial_game),
        presentation: RefCell::new(PresentationState {
            token_positions: initial_positions,
            dice_display: None,
            animating: false,
            animation_queue: VecDeque::new(),
            last_log: String::new(),
            selected_cell: None,
        }),
        audio: AudioEngine::new(),
        widgets: AppWidgets {
            window: window.clone(),
            status_label,
            turn_label,
            bank_label,
            auction_label,
            players_box,
            assets_box,
            board_cells,
            board_token_boxes,
            board_labels,
            center_card_box,
            log_buffer,
            log_view,
            human_spin,
            ai_spin,
            dice_left_label,
            dice_right_label,
            roll_button,
            buy_button,
            skip_button,
            end_turn_button,
            pay_jail_button,
            use_card_button,
            trade_button,
            bid_10_button,
            bid_50_button,
            bid_100_button,
            auction_pass_button,
        },
    });

    // ── Connections ──
    {
        let st = state.clone();
        new_game_button.connect_clicked(move |_| {
            let humans = st.widgets.human_spin.value_as_int() as usize;
            let ai = st.widgets.ai_spin.value_as_int() as usize;
            let config = GameConfig::sanitize(humans, ai);
            st.widgets.human_spin.set_value(config.humans as f64);
            st.widgets.ai_spin.set_value(config.ai as f64);
            let game = Game::new(config, random_seed());
            let positions = game.view().tokens.iter().map(|t| t.position).collect();
            *st.game.borrow_mut() = game;
            *st.presentation.borrow_mut() = PresentationState {
                token_positions: positions,
                dice_display: None,
                animating: false,
                animation_queue: VecDeque::new(),
                last_log: String::new(),
                selected_cell: None,
            };
            play_sound(&st, "ui_click.ogg");
            refresh_ui(&st);
            maybe_continue_ai_turn(&st);
        });
    }

    for idx in 0..40 {
        let cell = state.widgets.board_cells[idx].clone();
        let st = state.clone();
        let click = gtk::GestureClick::new();
        click.connect_pressed(move |_, _, _, _| {
            st.presentation.borrow_mut().selected_cell = Some(idx);
            play_sound(&st, "ui_click.ogg");
            refresh_card_display(&st);
        });
        cell.add_controller(click);
    }

    bind_action(&state, &state.widgets.roll_button, Action::RollDice);
    bind_action(
        &state,
        &state.widgets.buy_button,
        Action::BuyCurrentProperty,
    );
    bind_action(&state, &state.widgets.skip_button, Action::SkipPurchase);
    bind_action(&state, &state.widgets.end_turn_button, Action::EndTurn);
    bind_action(&state, &state.widgets.pay_jail_button, Action::PayJailFine);
    bind_action(&state, &state.widgets.use_card_button, Action::UseJailCard);
    bind_action(&state, &state.widgets.bid_10_button, Action::AuctionBid(10));
    bind_action(&state, &state.widgets.bid_50_button, Action::AuctionBid(50));
    bind_action(
        &state,
        &state.widgets.bid_100_button,
        Action::AuctionBid(100),
    );
    bind_action(
        &state,
        &state.widgets.auction_pass_button,
        Action::AuctionPass,
    );

    {
        let st = state.clone();
        state.widgets.trade_button.connect_clicked(move |_| {
            if !st.presentation.borrow().animating {
                show_trade_dialog(&st);
            }
        });
    }

    refresh_ui(&state);
    window.present();
}

// ── Helpers ──────────────────────────────────────────────────────────────────

fn section_title(text: &str) -> gtk::Label {
    let lbl = gtk::Label::new(Some(text));
    lbl.set_xalign(0.0);
    lbl.set_margin_start(6);
    lbl.set_margin_top(4);
    lbl.add_css_class("section-title");
    lbl
}

fn styled_button(label: &str, class1: &str, class2: &str) -> gtk::Button {
    let btn = gtk::Button::with_label(label);
    btn.add_css_class(class1);
    if !class2.is_empty() {
        btn.add_css_class(class2);
    }
    btn
}

fn bind_action(state: &SharedState, button: &gtk::Button, action: Action) {
    let st = state.clone();
    button.connect_clicked(move |_| handle_action(&st, action));
}

fn play_sound(state: &SharedState, file_name: &str) {
    if let Some(audio) = &state.audio {
        audio.play(file_name);
    }
}

fn clear_box(container: &gtk::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

fn scroll_log_to_bottom(log_view: &gtk::TextView) {
    let lv = log_view.clone();
    glib::idle_add_local_once(move || {
        let mut end = lv.buffer().end_iter();
        let _ = lv.scroll_to_iter(&mut end, 0.0, false, 0.0, 1.0);
    });
}

// ── Action handling ──────────────────────────────────────────────────────────

fn handle_action(state: &SharedState, action: Action) {
    if state.presentation.borrow().animating {
        return;
    }
    let events = {
        let mut game = state.game.borrow_mut();
        game.apply_action(action);
        game.take_animation_events()
    };
    start_animation_sequence(state, events);
}

fn start_animation_sequence(state: &SharedState, events: Vec<AnimationEvent>) {
    if events.is_empty() {
        sync_positions(state);
        refresh_ui(state);
        maybe_continue_ai_turn(state);
        return;
    }
    {
        let mut p = state.presentation.borrow_mut();
        p.animating = true;
        p.animation_queue = VecDeque::from(events);
    }
    refresh_ui(state);
    advance_animation(state);
}

fn advance_animation(state: &SharedState) {
    let next = state.presentation.borrow_mut().animation_queue.pop_front();
    let Some(event) = next else {
        sync_positions(state);
        state.presentation.borrow_mut().animating = false;
        refresh_ui(state);
        maybe_continue_ai_turn(state);
        return;
    };
    match event {
        AnimationEvent::DiceRoll { die_a, die_b } => animate_dice(state, die_a, die_b),
        AnimationEvent::TokenMove { player_id, path } => animate_token(state, player_id, path),
        AnimationEvent::CellPulse { position, style } => animate_pulse(state, position, style),
    }
}

fn sync_positions(state: &SharedState) {
    let positions = state
        .game
        .borrow()
        .view()
        .tokens
        .iter()
        .map(|t| t.position)
        .collect();
    state.presentation.borrow_mut().token_positions = positions;
}

fn animate_dice(state: &SharedState, die_a: u8, die_b: u8) {
    play_sound(state, "dice_roll.ogg");
    let st = state.clone();
    let mut frame = 0u8;
    glib::timeout_add_local(Duration::from_millis(65), move || {
        if frame < 10 {
            let a = (frame % 6) + 1;
            let b = ((frame * 3 + 2) % 6) + 1;
            st.presentation.borrow_mut().dice_display = Some((a, b));
            refresh_ui(&st);
            frame += 1;
            glib::ControlFlow::Continue
        } else {
            st.presentation.borrow_mut().dice_display = Some((die_a, die_b));
            refresh_ui(&st);
            advance_animation(&st);
            glib::ControlFlow::Break
        }
    });
}

fn animate_token(state: &SharedState, player_id: usize, path: Vec<usize>) {
    if path.is_empty() {
        advance_animation(state);
        return;
    }
    let st = state.clone();
    let mut idx = 0;
    glib::timeout_add_local(Duration::from_millis(110), move || {
        if idx < path.len() {
            if let Some(pos) = st
                .presentation
                .borrow_mut()
                .token_positions
                .get_mut(player_id)
            {
                *pos = path[idx];
            }
            play_sound(&st, "token_step.ogg");
            refresh_ui(&st);
            idx += 1;
            glib::ControlFlow::Continue
        } else {
            advance_animation(&st);
            glib::ControlFlow::Break
        }
    });
}

fn animate_pulse(state: &SharedState, position: usize, style: CellPulseStyle) {
    match style {
        CellPulseStyle::Land => {}
        CellPulseStyle::Purchase => play_sound(state, "purchase.ogg"),
        CellPulseStyle::Auction => play_sound(state, "auction.ogg"),
        CellPulseStyle::Jail => play_sound(state, "jail.ogg"),
    }
    let class = pulse_class(style);
    if let Some(cell) = state.widgets.board_cells.get(position) {
        cell.add_css_class(class);
    }
    let st = state.clone();
    glib::timeout_add_local_once(Duration::from_millis(250), move || {
        if let Some(cell) = st.widgets.board_cells.get(position) {
            cell.remove_css_class(class);
        }
        advance_animation(&st);
    });
}

fn maybe_continue_ai_turn(state: &SharedState) {
    if state.presentation.borrow().animating {
        return;
    }
    let action = {
        let game = state.game.borrow();
        if !game.actor_is_ai() || game.is_over() {
            None
        } else {
            game.choose_ai_action()
        }
    };
    if let Some(action) = action {
        let st = state.clone();
        glib::timeout_add_local_once(Duration::from_millis(300), move || {
            handle_action(&st, action);
        });
    }
}

// ── Refresh UI ───────────────────────────────────────────────────────────────

fn refresh_ui(state: &SharedState) {
    let view = state.game.borrow().view();
    let (tok_pos, dice, animating, log_changed) = {
        let mut p = state.presentation.borrow_mut();
        let lc = p.last_log != view.log;
        if lc {
            p.last_log = view.log.clone();
        }
        (p.token_positions.clone(), p.dice_display, p.animating, lc)
    };

    state.widgets.turn_label.set_text(&view.turn_banner);
    state.widgets.status_label.set_text(&view.status);
    state.widgets.bank_label.set_text(&view.bank_summary);
    state.widgets.auction_label.set_text(
        view.auction
            .as_ref()
            .map(|a| a.summary.as_str())
            .unwrap_or("Sin subasta activa."),
    );

    // Dice display with emoji
    state
        .widgets
        .dice_left_label
        .set_text(&dice_emoji(dice.map(|d| d.0)));
    state
        .widgets
        .dice_right_label
        .set_text(&dice_emoji(dice.map(|d| d.1)));

    // Board labels
    for (label, space) in state.widgets.board_labels.iter().zip(view.board.iter()) {
        let mut text = space.name.clone();
        if !space.short_details.is_empty() {
            text.push('\n');
            text.push_str(&space.short_details);
        }
        label.set_text(&text);
    }

    // Tokens on board
    for tb in &state.widgets.board_token_boxes {
        clear_box(tb);
    }
    for (pid, token) in view.tokens.iter().enumerate() {
        let pos = tok_pos.get(pid).copied().unwrap_or(token.position);
        if token.bankrupt {
            continue;
        }
        if let Some(tb) = state.widgets.board_token_boxes.get(pos) {
            tb.append(&token_chip(pid, 16, "token-board", Some(&token.short_name)));
        }
    }

    // Players panel
    clear_box(&state.widgets.players_box);
    for (pid, player) in view.players.iter().enumerate() {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        row.set_margin_start(4);
        row.set_margin_end(4);
        row.add_css_class("player-row");
        row.append(&token_chip(
            pid,
            22,
            "token-panel",
            view.tokens.get(pid).map(|t| t.short_name.as_str()),
        ));
        let info = gtk::Label::new(Some(&player.summary));
        info.set_xalign(0.0);
        info.set_wrap(true);
        info.set_hexpand(true);
        info.add_css_class("player-info");
        row.append(&info);
        state.widgets.players_box.append(&row);
    }

    // Assets
    clear_box(&state.widgets.assets_box);
    if view.managed_assets.is_empty() {
        let lbl = gtk::Label::new(Some("Sin propiedades que gestionar."));
        lbl.set_xalign(0.0);
        lbl.set_wrap(true);
        lbl.set_margin_start(8);
        lbl.add_css_class("dim-label");
        state.widgets.assets_box.append(&lbl);
    } else {
        for asset in &view.managed_assets {
            append_asset_row(state, asset);
        }
    }

    // Log
    if log_changed {
        state.widgets.log_buffer.set_text(&view.log);
        scroll_log_to_bottom(&state.widgets.log_view);
    }

    // Button sensitivity
    let a = &view.actions;
    state
        .widgets
        .roll_button
        .set_sensitive(a.roll && !animating);
    state.widgets.buy_button.set_sensitive(a.buy && !animating);
    state
        .widgets
        .skip_button
        .set_sensitive(a.skip_purchase && !animating);
    state
        .widgets
        .end_turn_button
        .set_sensitive(a.end_turn && !animating);
    state
        .widgets
        .pay_jail_button
        .set_sensitive(a.pay_jail && !animating);
    state
        .widgets
        .use_card_button
        .set_sensitive(a.use_jail_card && !animating);
    state
        .widgets
        .trade_button
        .set_sensitive(view.can_trade && !animating);
    state
        .widgets
        .bid_10_button
        .set_sensitive(a.auction_bid_10 && !animating);
    state
        .widgets
        .bid_50_button
        .set_sensitive(a.auction_bid_50 && !animating);
    state
        .widgets
        .bid_100_button
        .set_sensitive(a.auction_bid_100 && !animating);
    state
        .widgets
        .auction_pass_button
        .set_sensitive(a.auction_pass && !animating);

    refresh_card_display(state);
}

// ── Property card display ────────────────────────────────────────────────────

fn refresh_card_display(state: &SharedState) {
    let card_box = &state.widgets.center_card_box;
    clear_box(card_box);

    let selected = state.presentation.borrow().selected_cell;
    let Some(idx) = selected else {
        let title = gtk::Label::new(Some("🎩"));
        title.add_css_class("center-hat");
        let name = gtk::Label::new(Some("MONORUST"));
        name.add_css_class("center-title");
        let sub = gtk::Label::new(Some("Haz clic en una casilla\npara ver su tarjeta"));
        sub.add_css_class("center-subtitle");
        sub.set_justify(gtk::Justification::Center);
        card_box.append(&title);
        card_box.append(&name);
        card_box.append(&sub);
        return;
    };

    let card = state.game.borrow().space_card(idx);
    match card {
        SpaceCardView::Property(prop) => build_property_card(card_box, &prop),
        SpaceCardView::NonProperty { name, description } => {
            let w = gtk::Box::new(gtk::Orientation::Vertical, 4);
            w.add_css_class("property-card");
            w.set_halign(gtk::Align::Center);
            w.set_width_request(250);

            let hdr = gtk::Box::new(gtk::Orientation::Vertical, 2);
            hdr.add_css_class("card-header-special");
            let n = gtk::Label::new(Some(&name));
            n.add_css_class("card-name");
            hdr.append(&n);
            w.append(&hdr);

            let d = gtk::Label::new(Some(&description));
            d.set_wrap(true);
            d.set_justify(gtk::Justification::Center);
            d.set_margin_top(6);
            d.set_margin_bottom(6);
            d.set_margin_start(8);
            d.set_margin_end(8);
            d.add_css_class("card-description");
            w.append(&d);

            card_box.append(&w);
        }
    }
}

fn build_property_card(container: &gtk::Box, prop: &PropertyCardView) {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 0);
    card.add_css_class("property-card");
    card.set_halign(gtk::Align::Center);
    card.set_width_request(250);

    // Color header
    let header = gtk::Box::new(gtk::Orientation::Vertical, 2);
    header.add_css_class("card-color-band");
    if !prop.color_css.is_empty() {
        header.add_css_class(&prop.color_css);
    }

    let title_line = gtk::Label::new(Some("TÍTULO DE PROPIEDAD"));
    title_line.add_css_class("card-title-line");
    header.append(&title_line);

    let name_lbl = gtk::Label::new(Some(&prop.name));
    name_lbl.add_css_class("card-property-name");
    name_lbl.set_wrap(true);
    name_lbl.set_justify(gtk::Justification::Center);
    header.append(&name_lbl);
    card.append(&header);

    // Rent table
    let rent_box = gtk::Box::new(gtk::Orientation::Vertical, 1);
    rent_box.set_margin_start(14);
    rent_box.set_margin_end(14);
    rent_box.set_margin_top(6);

    for (label, value) in &prop.rent_table {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        let l = gtk::Label::new(Some(label));
        l.set_xalign(0.0);
        l.set_hexpand(true);
        l.add_css_class("card-rent-label");
        let r = gtk::Label::new(Some(&format!("${}", value)));
        r.set_xalign(1.0);
        r.add_css_class("card-rent-value");
        row.append(&l);
        row.append(&r);
        rent_box.append(&row);
    }
    card.append(&rent_box);

    // Separator
    let sep = gtk::Separator::new(gtk::Orientation::Horizontal);
    sep.set_margin_start(14);
    sep.set_margin_end(14);
    sep.set_margin_top(4);
    sep.set_margin_bottom(4);
    card.append(&sep);

    // Info rows
    let info = gtk::Box::new(gtk::Orientation::Vertical, 1);
    info.set_margin_start(14);
    info.set_margin_end(14);
    info.set_margin_bottom(4);

    add_card_info_row(&info, "Precio", &format!("${}", prop.price));
    if let Some(hc) = prop.house_cost {
        if hc > 0 {
            add_card_info_row(&info, "Casa", &format!("${}", hc));
        }
    }
    add_card_info_row(&info, "Hipoteca", &format!("${}", prop.mortgage_value));
    card.append(&info);

    // Status
    let owner = prop.owner.as_deref().unwrap_or("");
    if !owner.is_empty() || prop.buildings > 0 || prop.mortgaged {
        let status = gtk::Box::new(gtk::Orientation::Vertical, 2);
        status.set_margin_start(14);
        status.set_margin_end(14);
        status.set_margin_bottom(6);

        if !owner.is_empty() {
            let lbl = gtk::Label::new(Some(&format!("👤 {}", owner)));
            lbl.add_css_class("card-owner");
            status.append(&lbl);
        }
        if prop.buildings > 0 {
            let text = if prop.buildings == 5 {
                "🏨 Hotel".to_string()
            } else {
                format!("🏠 × {}", prop.buildings)
            };
            let lbl = gtk::Label::new(Some(&text));
            lbl.add_css_class("card-buildings");
            status.append(&lbl);
        }
        if prop.mortgaged {
            let lbl = gtk::Label::new(Some("⚠ HIPOTECADA"));
            lbl.add_css_class("card-mortgaged");
            status.append(&lbl);
        }
        card.append(&status);
    }

    container.append(&card);
}

fn add_card_info_row(container: &gtk::Box, label: &str, value: &str) {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    let l = gtk::Label::new(Some(label));
    l.set_xalign(0.0);
    l.set_hexpand(true);
    l.add_css_class("card-rent-label");
    let r = gtk::Label::new(Some(value));
    r.set_xalign(1.0);
    r.add_css_class("card-rent-value");
    row.append(&l);
    row.append(&r);
    container.append(&row);
}

// ── Asset management rows ────────────────────────────────────────────────────

fn append_asset_row(state: &SharedState, asset: &ManagedAssetView) {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    row.set_margin_start(4);
    row.set_margin_end(4);

    let info = gtk::Label::new(Some(&asset.summary));
    info.set_xalign(0.0);
    info.set_wrap(true);
    info.set_hexpand(true);
    info.add_css_class("asset-info");
    row.append(&info);

    let btns = gtk::Box::new(gtk::Orientation::Horizontal, 2);
    if asset.can_build {
        let b = gtk::Button::with_label("🏠");
        b.set_tooltip_text(Some("Construir casa"));
        b.add_css_class("asset-btn");
        let st = state.clone();
        let id = asset.id;
        b.connect_clicked(move |_| handle_action(&st, Action::Build(id)));
        btns.append(&b);
    }
    if asset.can_sell_building {
        let b = gtk::Button::with_label("💸");
        b.set_tooltip_text(Some("Vender mejora"));
        b.add_css_class("asset-btn");
        let st = state.clone();
        let id = asset.id;
        b.connect_clicked(move |_| handle_action(&st, Action::SellBuilding(id)));
        btns.append(&b);
    }
    if asset.can_mortgage {
        let b = gtk::Button::with_label("📉");
        b.set_tooltip_text(Some("Hipotecar"));
        b.add_css_class("asset-btn");
        let st = state.clone();
        let id = asset.id;
        b.connect_clicked(move |_| handle_action(&st, Action::Mortgage(id)));
        btns.append(&b);
    }
    if asset.can_unmortgage {
        let b = gtk::Button::with_label("📈");
        b.set_tooltip_text(Some("Deshipotecar"));
        b.add_css_class("asset-btn");
        let st = state.clone();
        let id = asset.id;
        b.connect_clicked(move |_| handle_action(&st, Action::Unmortgage(id)));
        btns.append(&b);
    }
    row.append(&btns);
    state.widgets.assets_box.append(&row);
}

// ── Trade dialog ─────────────────────────────────────────────────────────────

fn show_trade_dialog(state: &SharedState) {
    let (partners, offered, partner_lists) = {
        let g = state.game.borrow();
        (
            g.trade_partner_options(),
            g.trade_assets_for_current_player(),
            g.trade_partner_options()
                .into_iter()
                .map(|p| (p.id, g.trade_assets_for_player(p.id)))
                .collect::<Vec<_>>(),
        )
    };
    if partners.is_empty() {
        return;
    }

    let dialog = gtk::Dialog::builder()
        .transient_for(&state.widgets.window)
        .modal(true)
        .title("🤝 Proponer trato")
        .build();
    dialog.add_button("Cancelar", gtk::ResponseType::Cancel);
    dialog.add_button("Proponer", gtk::ResponseType::Accept);

    let grid = gtk::Grid::new();
    grid.set_row_spacing(6);
    grid.set_column_spacing(6);
    grid.set_margin_top(12);
    grid.set_margin_bottom(12);
    grid.set_margin_start(12);
    grid.set_margin_end(12);

    let partner_combo = gtk::ComboBoxText::new();
    for p in &partners {
        partner_combo.append(Some(&p.id.to_string()), &p.label);
    }
    partner_combo.set_active(Some(0));

    let offered_combo = gtk::ComboBoxText::new();
    fill_combo(&offered_combo, &offered, true);

    let requested_combo = gtk::ComboBoxText::new();
    fill_combo(&requested_combo, &partner_lists[0].1, true);

    let proposer_cash = gtk::SpinButton::with_range(0.0, 5000.0, 10.0);
    let partner_cash = gtk::SpinButton::with_range(0.0, 5000.0, 10.0);

    let mk_lbl = |text: &str| {
        let l = gtk::Label::new(Some(text));
        l.set_xalign(0.0);
        l
    };

    grid.attach(&mk_lbl("Jugador"), 0, 0, 1, 1);
    grid.attach(&partner_combo, 1, 0, 1, 1);
    grid.attach(&mk_lbl("Tu propiedad"), 0, 1, 1, 1);
    grid.attach(&offered_combo, 1, 1, 1, 1);
    grid.attach(&mk_lbl("Pides propiedad"), 0, 2, 1, 1);
    grid.attach(&requested_combo, 1, 2, 1, 1);
    grid.attach(&mk_lbl("Pagas $"), 0, 3, 1, 1);
    grid.attach(&proposer_cash, 1, 3, 1, 1);
    grid.attach(&mk_lbl("Te pagan $"), 0, 4, 1, 1);
    grid.attach(&partner_cash, 1, 4, 1, 1);

    dialog.content_area().append(&grid);

    {
        let rc = requested_combo.clone();
        let pl = partner_lists.clone();
        partner_combo.connect_changed(move |combo| {
            let pid = combo
                .active_id()
                .and_then(|v| v.as_str().parse::<usize>().ok());
            let assets = pid
                .and_then(|id| {
                    pl.iter()
                        .find(|(cid, _)| *cid == id)
                        .map(|(_, a)| a.clone())
                })
                .unwrap_or_default();
            fill_combo(&rc, &assets, true);
        });
    }

    {
        let st = state.clone();
        let pc = partner_combo.clone();
        let oc = offered_combo.clone();
        let rc = requested_combo.clone();
        let pc_cash = proposer_cash.clone();
        let pt_cash = partner_cash.clone();

        dialog.connect_response(move |dlg, resp| {
            if resp == gtk::ResponseType::Accept {
                if let Some(partner_id) = pc
                    .active_id()
                    .and_then(|v| v.as_str().parse::<usize>().ok())
                {
                    let proposal = TradeProposal {
                        partner_id,
                        offered_asset: combo_asset_id(&oc),
                        requested_asset: combo_asset_id(&rc),
                        proposer_cash: pc_cash.value_as_int(),
                        partner_cash: pt_cash.value_as_int(),
                    };
                    let ptype = st.game.borrow().player_type(partner_id);
                    if ptype == Some(PlayerType::Human) {
                        let summary = format!(
                            "Trato propuesto a {}:\nOfreces: {}\nPides: {}\nPagas: ${}\nRecibes: ${}",
                            pc.active_text().as_deref().unwrap_or("?"),
                            oc.active_text().as_deref().unwrap_or("nada"),
                            rc.active_text().as_deref().unwrap_or("nada"),
                            pc_cash.value_as_int(),
                            pt_cash.value_as_int()
                        );
                        show_trade_confirm(&st, proposal, &summary);
                    } else {
                        submit_trade(&st, proposal);
                    }
                }
            }
            dlg.close();
        });
    }

    dialog.present();
}

fn fill_combo(combo: &gtk::ComboBoxText, assets: &[TradeAssetOption], include_none: bool) {
    combo.remove_all();
    if include_none {
        combo.append(Some("none"), "(ninguna)");
    }
    for a in assets {
        combo.append(Some(&a.id.to_string()), &a.label);
    }
    combo.set_active(Some(0));
}

fn combo_asset_id(combo: &gtk::ComboBoxText) -> Option<usize> {
    combo.active_id().and_then(|v| {
        if v.as_str() == "none" {
            None
        } else {
            v.as_str().parse().ok()
        }
    })
}

fn submit_trade(state: &SharedState, proposal: TradeProposal) {
    play_sound(state, "ui_click.ogg");
    state.game.borrow_mut().propose_trade(proposal);
    start_animation_sequence(state, Vec::new());
}

fn show_trade_confirm(state: &SharedState, proposal: TradeProposal, summary: &str) {
    let dialog = gtk::Dialog::builder()
        .transient_for(&state.widgets.window)
        .modal(true)
        .title("¿Aceptar trato?")
        .build();
    dialog.add_button("Rechazar", gtk::ResponseType::Cancel);
    dialog.add_button("Aceptar", gtk::ResponseType::Accept);

    let lbl = gtk::Label::new(Some(summary));
    lbl.set_wrap(true);
    lbl.set_margin_top(12);
    lbl.set_margin_bottom(12);
    lbl.set_margin_start(12);
    lbl.set_margin_end(12);
    dialog.content_area().append(&lbl);

    let st = state.clone();
    dialog.connect_response(move |dlg, resp| {
        if resp == gtk::ResponseType::Accept {
            submit_trade(&st, proposal);
        }
        dlg.close();
    });
    dialog.present();
}

// ── Board construction ───────────────────────────────────────────────────────

fn build_board() -> (
    gtk::ScrolledWindow,
    Vec<gtk::Box>,
    Vec<gtk::Box>,
    Vec<gtk::Label>,
    gtk::Box,
) {
    let grid = gtk::Grid::new();
    grid.set_row_spacing(1);
    grid.set_column_spacing(1);
    grid.set_row_homogeneous(false);
    grid.set_column_homogeneous(true);

    let mut cells: Vec<Option<gtk::Box>> = vec![None; 40];
    let mut token_boxes: Vec<Option<gtk::Box>> = vec![None; 40];
    let mut labels: Vec<Option<gtk::Label>> = vec![None; 40];

    for si in 0..40 {
        let frame = gtk::Frame::new(None);
        frame.set_width_request(84);
        frame.add_css_class("cell-frame");

        let cell = gtk::Box::new(gtk::Orientation::Vertical, 0);
        cell.set_margin_top(1);
        cell.set_margin_bottom(1);
        cell.set_margin_start(1);
        cell.set_margin_end(1);
        cell.add_css_class("board-cell");
        cell.add_css_class(cell_css_class(si));

        // Color strip at top for property cells
        let color_strip = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        color_strip.add_css_class("color-strip");
        color_strip.add_css_class(cell_css_class(si));
        color_strip.set_size_request(-1, 4);
        cell.append(&color_strip);

        let token_box = gtk::Box::new(gtk::Orientation::Horizontal, 1);
        token_box.set_halign(gtk::Align::Center);
        token_box.add_css_class("token-row");
        cell.append(&token_box);

        let label = gtk::Label::new(None);
        label.set_wrap(true);
        label.set_lines(2);
        label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        label.set_xalign(0.5);
        label.set_yalign(0.0);
        label.add_css_class("cell-label");
        cell.append(&label);

        frame.set_child(Some(&cell));
        let (col, row) = board_coords(si);
        grid.attach(&frame, col, row, 1, 1);
        cells[si] = Some(cell);
        token_boxes[si] = Some(token_box);
        labels[si] = Some(label);
    }

    // Center
    let center_frame = gtk::Frame::new(None);
    center_frame.add_css_class("board-center");
    let center_card = gtk::Box::new(gtk::Orientation::Vertical, 4);
    center_card.set_valign(gtk::Align::Center);
    center_card.set_halign(gtk::Align::Center);
    center_card.set_margin_top(8);
    center_card.set_margin_bottom(8);
    center_card.set_margin_start(8);
    center_card.set_margin_end(8);

    let hat = gtk::Label::new(Some("🎩"));
    hat.add_css_class("center-hat");
    let title = gtk::Label::new(Some("MONORUST"));
    title.add_css_class("center-title");
    let sub = gtk::Label::new(Some("Haz clic en una casilla\npara ver su tarjeta"));
    sub.add_css_class("center-subtitle");
    sub.set_justify(gtk::Justification::Center);
    center_card.append(&hat);
    center_card.append(&title);
    center_card.append(&sub);

    center_frame.set_child(Some(&center_card));
    grid.attach(&center_frame, 1, 1, 9, 9);

    let scrolled = gtk::ScrolledWindow::new();
    scrolled.set_min_content_width(700);
    scrolled.set_hexpand(true);
    scrolled.set_vexpand(true);
    scrolled.set_child(Some(&grid));

    let cells = cells.into_iter().map(|c| c.unwrap()).collect();
    let token_boxes = token_boxes.into_iter().map(|t| t.unwrap()).collect();
    let labels = labels.into_iter().map(|l| l.unwrap()).collect();

    (scrolled, cells, token_boxes, labels, center_card)
}

fn build_dice_panel() -> (gtk::Box, gtk::Label, gtk::Label) {
    let panel = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    panel.set_valign(gtk::Align::Center);
    let dl = gtk::Label::new(Some("⚀"));
    dl.add_css_class("dice-face");
    let dr = gtk::Label::new(Some("⚀"));
    dr.add_css_class("dice-face");
    panel.append(&dl);
    panel.append(&dr);
    (panel, dl, dr)
}

// ── Token rendering ──────────────────────────────────────────────────────────

fn token_chip(player_id: usize, size: i32, class: &str, tooltip: Option<&str>) -> gtk::Box {
    let wrapper = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    wrapper.add_css_class("token-slot");
    wrapper.add_css_class(class);
    wrapper.add_css_class(&format!("player-color-{}", player_id % 4));
    wrapper.set_tooltip_text(tooltip);
    let pic = gtk::Picture::for_filename(token_path(player_id));
    pic.set_can_shrink(true);
    pic.set_size_request(size, size);
    wrapper.append(&pic);
    wrapper
}

fn token_path(player_id: usize) -> PathBuf {
    const TOKENS: [&str; 10] = [
        "pawn.png",
        "chess_king.png",
        "chess_queen.png",
        "chess_rook.png",
        "chess_knight.png",
        "chess_bishop.png",
        "crown_a.png",
        "crown_b.png",
        "shield.png",
        "sword.png",
    ];
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets/tokens")
        .join(TOKENS[player_id % TOKENS.len()])
}

// ── Board mapping ────────────────────────────────────────────────────────────

fn board_coords(si: usize) -> (i32, i32) {
    match si {
        0 => (10, 10),
        1..=9 => (10 - si as i32, 10),
        10 => (0, 10),
        11..=19 => (0, 20 - si as i32),
        20 => (0, 0),
        21..=29 => ((si - 20) as i32, 0),
        30 => (10, 0),
        31..=39 => (10, (si - 30) as i32),
        _ => (0, 0),
    }
}

fn cell_css_class(si: usize) -> &'static str {
    match si {
        0 => "cell-go",
        1 | 3 => "cell-brown",
        2 | 17 | 33 => "cell-chest",
        4 | 38 => "cell-tax",
        5 | 15 | 25 | 35 => "cell-rail",
        6 | 8 | 9 => "cell-lightblue",
        7 | 22 | 36 => "cell-chance",
        10 => "cell-jail",
        11 | 13 | 14 => "cell-pink",
        12 | 28 => "cell-utility",
        16 | 18 | 19 => "cell-orange",
        20 => "cell-parking",
        21 | 23 | 24 => "cell-red",
        26 | 27 | 29 => "cell-yellow",
        30 => "cell-gotojail",
        31 | 32 | 34 => "cell-green",
        37 | 39 => "cell-darkblue",
        _ => "cell-neutral",
    }
}

fn pulse_class(style: CellPulseStyle) -> &'static str {
    match style {
        CellPulseStyle::Land => "pulse-land",
        CellPulseStyle::Purchase => "pulse-purchase",
        CellPulseStyle::Auction => "pulse-auction",
        CellPulseStyle::Jail => "pulse-jail",
    }
}

fn dice_emoji(val: Option<u8>) -> String {
    match val {
        Some(1) => "⚀".into(),
        Some(2) => "⚁".into(),
        Some(3) => "⚂".into(),
        Some(4) => "⚃".into(),
        Some(5) => "⚄".into(),
        Some(6) => "⚅".into(),
        _ => "🎲".into(),
    }
}

// ── CSS ──────────────────────────────────────────────────────────────────────

fn install_css() {
    let provider = gtk::CssProvider::new();
    provider.load_from_data(MONOPOLY_CSS);
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

const MONOPOLY_CSS: &str = "
/* ═══════════ MONOPOLY ULTIMATE THEME ═══════════ */

/* — Global — */
window {
    background: #1b5e20;
}

/* — Top bar — */
.top-bar {
    background: #0d3311;
    border-radius: 8px;
    padding: 6px 12px;
    margin-bottom: 2px;
}

.app-logo {
    font-size: 22px;
    font-weight: 900;
    color: #ffd600;
    font-family: 'Liberation Serif', 'Georgia', serif;
    letter-spacing: 2px;
    margin-right: 12px;
}

.turn-banner {
    font-size: 13px;
    font-weight: 700;
    color: #e8f5e9;
}

.new-game-btn {
    background: #ffd600;
    color: #1b5e20;
    font-weight: 800;
    border-radius: 6px;
    padding: 4px 12px;
}
.new-game-btn:hover {
    background: #ffea00;
}

/* — Status bar — */
.status-text {
    font-size: 11px;
    color: #c8e6c9;
}
.bank-text {
    font-size: 10px;
    color: #81c784;
    font-family: 'Liberation Mono', monospace;
}

/* — Sidebar — */
.sidebar {
    background: #0a280e;
    border-radius: 8px;
    border: 2px solid #2e7d32;
    padding: 4px;
}

.section-title {
    font-size: 12px;
    font-weight: 800;
    color: #ffd600;
    border-bottom: 1px solid #2e7d32;
    padding-bottom: 2px;
    margin-bottom: 2px;
}

.player-row {
    background: rgba(255,255,255,0.05);
    border-radius: 4px;
    padding: 2px 4px;
}

.player-info {
    font-size: 10px;
    color: #e0e0e0;
    font-family: 'Liberation Mono', monospace;
}

.asset-info {
    font-size: 9px;
    color: #c8e6c9;
    font-family: 'Liberation Mono', monospace;
}

.auction-text {
    font-size: 10px;
    color: #ce93d8;
}

.log-text {
    font-size: 9px;
    color: #a5d6a7;
    background: rgba(0,0,0,0.3);
    font-family: 'Liberation Mono', monospace;
}

/* — Action buttons — */
.action-btn {
    font-size: 10px;
    font-weight: 700;
    border-radius: 5px;
    padding: 4px 6px;
    background: #2e7d32;
    color: #e8f5e9;
    border: 1px solid #43a047;
}
.action-btn:hover {
    background: #43a047;
}
.action-btn:disabled {
    background: #1a3a1e;
    color: #4a6a4e;
    border-color: #2a4a2e;
}

.action-roll {
    background: #c62828;
    border-color: #e53935;
    color: #fff;
}
.action-roll:hover { background: #e53935; }

.action-buy {
    background: #1565c0;
    border-color: #1e88e5;
    color: #fff;
}
.action-buy:hover { background: #1e88e5; }

.action-end {
    background: #e65100;
    border-color: #ef6c00;
    color: #fff;
}
.action-end:hover { background: #ef6c00; }

.action-trade {
    background: #6a1b9a;
    border-color: #8e24aa;
    color: #fff;
}
.action-trade:hover { background: #8e24aa; }

.bid-btn {
    font-size: 9px;
    font-weight: 700;
    border-radius: 4px;
    padding: 3px 5px;
    background: #4a148c;
    color: #e1bee7;
    border: 1px solid #7b1fa2;
}
.bid-btn:hover { background: #6a1b9a; }
.bid-btn:disabled { background: #1a0a2e; color: #4a3a5e; }

.bid-pass {
    background: #424242;
    border-color: #616161;
    color: #bdbdbd;
}

.asset-btn {
    font-size: 12px;
    padding: 2px 6px;
    border-radius: 4px;
    background: #37474f;
    border: 1px solid #546e7a;
    min-width: 24px;
}
.asset-btn:hover { background: #546e7a; }

/* — Dice — */
.dice-face {
    font-size: 32px;
    min-width: 28px;
    padding: 2px 4px;
    background: #fafafa;
    color: #212121;
    border-radius: 6px;
    border: 2px solid #424242;
    box-shadow: 1px 1px 3px rgba(0,0,0,0.5);
}

/* — Board cells — */
.cell-frame {
    background: #194d19;
    border: none;
    border-radius: 3px;
}

.board-cell {
    border-radius: 3px;
    padding: 1px;
    background: #194d19;
}

.color-strip {
    border-radius: 2px 2px 0 0;
    min-height: 5px;
}

.cell-label {
    font-size: 7px;
    font-weight: 700;
    color: #e8f5e9;
    font-family: 'Liberation Sans', sans-serif;
}

/* Board cell colors */
.cell-go { background: #c62828; }
.cell-go .color-strip { background: #f44336; }

.cell-brown { background: #263238; }
.cell-brown .color-strip { background: #795548; }

.cell-lightblue { background: #263238; }
.cell-lightblue .color-strip { background: #4fc3f7; }

.cell-pink { background: #263238; }
.cell-pink .color-strip { background: #f06292; }

.cell-orange { background: #263238; }
.cell-orange .color-strip { background: #ff9800; }

.cell-red { background: #263238; }
.cell-red .color-strip { background: #f44336; }

.cell-yellow { background: #263238; }
.cell-yellow .color-strip { background: #ffeb3b; }

.cell-green { background: #263238; }
.cell-green .color-strip { background: #66bb6a; }

.cell-darkblue { background: #263238; }
.cell-darkblue .color-strip { background: #1565c0; }

.cell-rail { background: #37474f; }
.cell-rail .color-strip { background: #78909c; }

.cell-utility { background: #37474f; }
.cell-utility .color-strip { background: #a1887f; }

.cell-chance { background: #e65100; }
.cell-chance .color-strip { background: #ff9100; }

.cell-chest { background: #00695c; }
.cell-chest .color-strip { background: #26a69a; }

.cell-tax { background: #455a64; }
.cell-tax .color-strip { background: #78909c; }

.cell-jail { background: #e65100; }
.cell-jail .color-strip { background: #ff6d00; }

.cell-parking { background: #c62828; }
.cell-parking .color-strip { background: #ef5350; }

.cell-gotojail { background: #4a148c; }
.cell-gotojail .color-strip { background: #7b1fa2; }

.cell-neutral { background: #263238; }
.cell-neutral .color-strip { background: #546e7a; }

/* — Pulses — */
.pulse-land { outline: 2px solid #ffffff; outline-offset: -2px; }
.pulse-purchase { outline: 3px solid #ffd600; outline-offset: -2px; }
.pulse-auction { outline: 3px solid #ce93d8; outline-offset: -2px; }
.pulse-jail { outline: 3px solid #ff5252; outline-offset: -2px; }

/* — Token slots — */
.token-row { min-height: 14px; }

.token-slot {
    border-radius: 999px;
    border: 2px solid rgba(255,255,255,0.6);
}

.player-color-0 { background: #e53935; }
.player-color-1 { background: #1e88e5; }
.player-color-2 { background: #43a047; }
.player-color-3 { background: #fb8c00; }

.token-board {
    padding: 1px;
    min-width: 14px;
    min-height: 14px;
}

.token-panel {
    padding: 3px;
    min-width: 22px;
    min-height: 22px;
}

/* — Board center — */
.board-center {
    background: #1b5e20;
    border: 3px solid #ffd600;
    border-radius: 8px;
}

.center-hat {
    font-size: 48px;
}

.center-title {
    font-size: 28px;
    font-weight: 900;
    color: #ffd600;
    font-family: 'Liberation Serif', 'Georgia', serif;
    letter-spacing: 4px;
}

.center-subtitle {
    font-size: 11px;
    color: #a5d6a7;
    font-style: italic;
}

/* — Property cards — */
.property-card {
    background: #fffde7;
    border: 2px solid #212121;
    border-radius: 8px;
    box-shadow: 3px 3px 10px rgba(0,0,0,0.5);
    min-width: 230px;
}

.card-color-band {
    padding: 8px 14px;
    border-radius: 6px 6px 0 0;
    min-height: 40px;
}
.card-color-band.cell-brown .color-strip,
.card-color-band.cell-brown { background: #795548; }
.card-color-band.cell-lightblue { background: #4fc3f7; }
.card-color-band.cell-pink { background: #f06292; }
.card-color-band.cell-orange { background: #ff9800; }
.card-color-band.cell-red { background: #f44336; }
.card-color-band.cell-yellow { background: #ffeb3b; }
.card-color-band.cell-green { background: #66bb6a; }
.card-color-band.cell-darkblue { background: #1565c0; }
.card-color-band.cell-rail { background: #546e7a; }
.card-color-band.cell-utility { background: #a1887f; }

/* Remap game.rs CSS names to our new cell classes */
.card-color-band.board-brown { background: #795548; }
.card-color-band.board-light-blue { background: #4fc3f7; }
.card-color-band.board-pink { background: #f06292; }
.card-color-band.board-orange { background: #ff9800; }
.card-color-band.board-red { background: #f44336; }
.card-color-band.board-yellow { background: #ffeb3b; }
.card-color-band.board-green { background: #66bb6a; }
.card-color-band.board-dark-blue { background: #1565c0; }
.card-color-band.board-rail { background: #546e7a; }
.card-color-band.board-utility { background: #a1887f; }

.card-title-line {
    font-size: 7px;
    font-weight: 600;
    color: rgba(255,255,255,0.85);
    letter-spacing: 2px;
}

.card-color-band.board-light-blue .card-title-line,
.card-color-band.board-yellow .card-title-line,
.card-color-band.board-orange .card-title-line,
.card-color-band.cell-lightblue .card-title-line,
.card-color-band.cell-yellow .card-title-line,
.card-color-band.cell-orange .card-title-line {
    color: #212121;
}

.card-property-name {
    font-size: 15px;
    font-weight: 800;
    color: #fff;
    text-shadow: 0 1px 3px rgba(0,0,0,0.5);
    font-family: 'Liberation Serif', 'Georgia', serif;
}

.card-color-band.board-light-blue .card-property-name,
.card-color-band.board-yellow .card-property-name,
.card-color-band.board-orange .card-property-name,
.card-color-band.cell-lightblue .card-property-name,
.card-color-band.cell-yellow .card-property-name,
.card-color-band.cell-orange .card-property-name {
    color: #212121;
    text-shadow: none;
}

.card-rent-label {
    font-size: 9px;
    color: #424242;
}
.card-rent-value {
    font-size: 9px;
    font-weight: 700;
    color: #1b5e20;
}

.card-owner {
    font-size: 10px;
    font-weight: 700;
    color: #1565c0;
}
.card-buildings {
    font-size: 10px;
    color: #2e7d32;
}
.card-mortgaged {
    font-size: 10px;
    font-weight: 800;
    color: #c62828;
}

.card-header-special {
    background: #e0e0e0;
    padding: 8px 12px;
    border-radius: 6px 6px 0 0;
}
.card-name {
    font-size: 14px;
    font-weight: 800;
    color: #212121;
    font-family: 'Liberation Serif', 'Georgia', serif;
}
.card-description {
    font-size: 9px;
    color: #424242;
}

.dim-label {
    color: #4a6a4e;
    font-size: 10px;
}
";
