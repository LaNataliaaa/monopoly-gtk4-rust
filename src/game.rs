use std::time::{SystemTime, UNIX_EPOCH};

const BOARD_SIZE: usize = 40;
const START_CASH: i32 = 1_500;
const PASS_GO_BONUS: i32 = 200;
const JAIL_FINE: i32 = 50;
const MAX_LOG_LINES: usize = 120;
const BANK_HOUSES_MAX: u8 = 32;
const BANK_HOTELS_MAX: u8 = 12;
const MORTGAGE_TRANSFER_INTEREST_PERCENT: i32 = 10;

pub fn random_seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerType {
    Human,
    AI,
}

impl PlayerType {
    fn label(self) -> &'static str {
        match self {
            Self::Human => "Humano",
            Self::AI => "IA",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    RollDice,
    BuyCurrentProperty,
    SkipPurchase,
    EndTurn,
    PayJailFine,
    UseJailCard,
    AuctionBid(i32),
    AuctionPass,
    Build(usize),
    SellBuilding(usize),
    Mortgage(usize),
    Unmortgage(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct GameConfig {
    pub humans: usize,
    pub ai: usize,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self { humans: 2, ai: 2 }
    }
}

impl GameConfig {
    pub fn sanitize(humans: usize, ai: usize) -> Self {
        let mut humans = humans.clamp(1, 4);
        let mut ai = ai.clamp(0, 3);

        if humans + ai < 2 {
            ai = 2 - humans;
        }

        if humans + ai > 4 {
            ai = 4usize.saturating_sub(humans);
        }

        if humans + ai < 2 {
            humans = 2;
            ai = 0;
        }

        Self { humans, ai }
    }

    fn total_players(self) -> usize {
        self.humans + self.ai
    }
}

#[derive(Clone)]
pub struct GameView {
    pub turn_banner: String,
    pub status: String,
    pub bank_summary: String,
    pub auction: Option<AuctionView>,
    pub board: Vec<SpaceView>,
    pub tokens: Vec<TokenView>,
    pub players: Vec<PlayerView>,
    pub managed_assets: Vec<ManagedAssetView>,
    pub actions: ActionAvailability,
    pub can_trade: bool,
    pub log: String,
}

#[derive(Clone)]
pub struct SpaceView {
    pub name: String,
    pub short_details: String,
    pub details: String,
}

#[derive(Clone)]
pub struct PropertyCardView {
    pub name: String,
    pub kind_label: String,
    pub color_css: String,
    pub price: i32,
    pub mortgage_value: i32,
    pub owner: Option<String>,
    pub mortgaged: bool,
    pub buildings: u8,
    pub rent_table: Vec<(String, i32)>,
    pub house_cost: Option<i32>,
}

#[derive(Clone)]
pub enum SpaceCardView {
    Property(PropertyCardView),
    NonProperty { name: String, description: String },
}

#[derive(Clone)]
pub struct PlayerView {
    pub summary: String,
}

#[derive(Clone)]
pub struct ManagedAssetView {
    pub id: usize,
    pub summary: String,
    pub can_build: bool,
    pub can_sell_building: bool,
    pub can_mortgage: bool,
    pub can_unmortgage: bool,
}

#[derive(Clone, Default)]
pub struct ActionAvailability {
    pub roll: bool,
    pub buy: bool,
    pub skip_purchase: bool,
    pub end_turn: bool,
    pub pay_jail: bool,
    pub use_jail_card: bool,
    pub auction_bid_10: bool,
    pub auction_bid_50: bool,
    pub auction_bid_100: bool,
    pub auction_pass: bool,
}

#[derive(Clone)]
pub struct AuctionView {
    pub summary: String,
}

#[derive(Clone)]
pub struct TokenView {
    pub short_name: String,
    pub position: usize,
    pub bankrupt: bool,
}

#[derive(Clone)]
pub enum AnimationEvent {
    DiceRoll {
        die_a: u8,
        die_b: u8,
    },
    TokenMove {
        player_id: usize,
        path: Vec<usize>,
    },
    CellPulse {
        position: usize,
        style: CellPulseStyle,
    },
}

#[derive(Clone, Copy)]
pub enum CellPulseStyle {
    Land,
    Purchase,
    Auction,
    Jail,
}

#[derive(Clone)]
pub struct TradePlayerOption {
    pub id: usize,
    pub label: String,
}

#[derive(Clone)]
pub struct TradeAssetOption {
    pub id: usize,
    pub label: String,
}

#[derive(Clone, Copy, Debug)]
pub struct TradeProposal {
    pub partner_id: usize,
    pub offered_asset: Option<usize>,
    pub requested_asset: Option<usize>,
    pub proposer_cash: i32,
    pub partner_cash: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ColorGroup {
    Brown,
    LightBlue,
    Pink,
    Orange,
    Red,
    Yellow,
    Green,
    DarkBlue,
}

impl ColorGroup {
    fn label(self) -> &'static str {
        match self {
            Self::Brown => "Marron",
            Self::LightBlue => "Celeste",
            Self::Pink => "Rosa",
            Self::Orange => "Naranja",
            Self::Red => "Rojo",
            Self::Yellow => "Amarillo",
            Self::Green => "Verde",
            Self::DarkBlue => "Azul oscuro",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DeckKind {
    Chance,
    CommunityChest,
}

impl DeckKind {
    fn label(self) -> &'static str {
        match self {
            Self::Chance => "Suerte",
            Self::CommunityChest => "Caja comunal",
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum AssetKind {
    Street {
        color: ColorGroup,
        house_cost: i32,
        rents: [i32; 6],
    },
    Railroad,
    Utility,
}

#[derive(Clone, Debug)]
struct AssetData {
    board_index: usize,
    name: &'static str,
    price: i32,
    mortgage_value: i32,
    kind: AssetKind,
}

#[derive(Clone, Debug)]
struct AssetState {
    owner: Option<usize>,
    mortgaged: bool,
    buildings: u8,
}

#[derive(Clone, Copy, Debug)]
enum SpaceKind {
    Go,
    Asset(usize),
    Tax(i32),
    Card(DeckKind),
    Jail,
    FreeParking,
    GoToJail,
}

#[derive(Clone, Debug)]
struct SpaceData {
    #[allow(dead_code)]
    index: usize,
    name: &'static str,
    kind: SpaceKind,
}

#[derive(Clone, Copy, Debug)]
enum CardEffect {
    MoveTo(usize),
    MoveRelative(isize),
    MoveToNearestRailroad { double_rent: bool },
    MoveToNearestUtility,
    Collect(i32),
    Pay(i32),
    CollectFromEach(i32),
    PayEach(i32),
    Repairs { per_house: i32, per_hotel: i32 },
    GoToJail,
    GetOutOfJail(DeckKind),
}

#[derive(Clone, Debug)]
struct Card {
    text: &'static str,
    effect: CardEffect,
}

#[derive(Clone, Debug)]
struct Player {
    name: String,
    short_name: String,
    kind: PlayerType,
    cash: i32,
    position: usize,
    in_jail: bool,
    jail_turns: u8,
    chance_jail_cards: u8,
    chest_jail_cards: u8,
    bankrupt: bool,
}

#[derive(Clone, Debug)]
struct SimpleRng {
    state: u64,
}

impl SimpleRng {
    fn new(seed: u64) -> Self {
        Self { state: seed.max(1) }
    }

    fn next_u32(&mut self) -> u32 {
        let mut value = self.state;
        value ^= value << 13;
        value ^= value >> 7;
        value ^= value << 17;
        self.state = value;
        (value >> 16) as u32
    }

    fn range(&mut self, max_exclusive: usize) -> usize {
        if max_exclusive <= 1 {
            return 0;
        }

        (self.next_u32() as usize) % max_exclusive
    }

    fn roll_dice(&mut self) -> (u8, u8) {
        ((self.range(6) + 1) as u8, (self.range(6) + 1) as u8)
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for index in (1..items.len()).rev() {
            let swap_index = self.range(index + 1);
            items.swap(index, swap_index);
        }
    }
}

#[derive(Clone, Debug)]
struct AuctionState {
    asset_id: usize,
    highest_bid: i32,
    highest_bidder: Option<usize>,
    current_bidder: usize,
    passed: Vec<bool>,
}

#[derive(Clone, Copy)]
struct SimulatedTrade {
    proposer: usize,
    proposal: TradeProposal,
}

pub struct Game {
    spaces: Vec<SpaceData>,
    assets: Vec<AssetData>,
    asset_state: Vec<AssetState>,
    players: Vec<Player>,
    chance_cards: Vec<Card>,
    chance_available: Vec<bool>,
    chance_index: usize,
    chest_cards: Vec<Card>,
    chest_available: Vec<bool>,
    chest_index: usize,
    current_player: usize,
    turn_has_rolled: bool,
    extra_roll_available: bool,
    jail_decision_pending: bool,
    consecutive_doubles: u8,
    pending_purchase: Option<usize>,
    last_roll: Option<(u8, u8)>,
    bank_houses: u8,
    bank_hotels: u8,
    auction: Option<AuctionState>,
    bank_auction_queue: Vec<usize>,
    animation_events: Vec<AnimationEvent>,
    next_rent_multiplier: i32,
    next_forced_utility_roll: Option<(i32, i32)>,
    log: Vec<String>,
    rng: SimpleRng,
}

impl Game {
    pub fn new(config: GameConfig, seed: u64) -> Self {
        let config = GameConfig::sanitize(config.humans, config.ai);
        let assets = build_assets();
        let spaces = build_spaces();
        let asset_state = assets
            .iter()
            .map(|_| AssetState {
                owner: None,
                mortgaged: false,
                buildings: 0,
            })
            .collect();

        let mut players = Vec::with_capacity(config.total_players());
        for human_index in 0..config.humans {
            players.push(Player {
                name: format!("Jugador {}", human_index + 1),
                short_name: format!("H{}", human_index + 1),
                kind: PlayerType::Human,
                cash: START_CASH,
                position: 0,
                in_jail: false,
                jail_turns: 0,
                chance_jail_cards: 0,
                chest_jail_cards: 0,
                bankrupt: false,
            });
        }
        for ai_index in 0..config.ai {
            players.push(Player {
                name: format!("CPU {}", ai_index + 1),
                short_name: format!("AI{}", ai_index + 1),
                kind: PlayerType::AI,
                cash: START_CASH,
                position: 0,
                in_jail: false,
                jail_turns: 0,
                chance_jail_cards: 0,
                chest_jail_cards: 0,
                bankrupt: false,
            });
        }

        let mut rng = SimpleRng::new(seed);
        let mut chance_cards = build_chance_cards();
        rng.shuffle(&mut chance_cards);
        let mut chest_cards = build_community_chest_cards();
        rng.shuffle(&mut chest_cards);

        let mut game = Self {
            spaces,
            assets,
            asset_state,
            players,
            chance_available: vec![true; chance_cards.len()],
            chance_cards,
            chance_index: 0,
            chest_available: vec![true; chest_cards.len()],
            chest_cards,
            chest_index: 0,
            current_player: 0,
            turn_has_rolled: false,
            extra_roll_available: false,
            jail_decision_pending: false,
            consecutive_doubles: 0,
            pending_purchase: None,
            last_roll: None,
            bank_houses: BANK_HOUSES_MAX,
            bank_hotels: BANK_HOTELS_MAX,
            auction: None,
            bank_auction_queue: Vec::new(),
            animation_events: Vec::new(),
            next_rent_multiplier: 1,
            next_forced_utility_roll: None,
            log: Vec::new(),
            rng,
        };

        game.push_log("Partida iniciada: reglas avanzadas, subastas y tratos activos.");
        game.start_turn();
        game
    }

    pub fn is_over(&self) -> bool {
        self.active_player_ids().len() <= 1
    }

    pub fn actor_is_ai(&self) -> bool {
        if self.is_over() {
            return false;
        }

        if let Some(auction) = &self.auction {
            return self.players[auction.current_bidder].kind == PlayerType::AI;
        }

        self.players[self.current_player].kind == PlayerType::AI
    }

    pub fn player_type(&self, player_id: usize) -> Option<PlayerType> {
        self.players.get(player_id).map(|player| player.kind)
    }

    pub fn take_animation_events(&mut self) -> Vec<AnimationEvent> {
        std::mem::take(&mut self.animation_events)
    }

    pub fn view(&self) -> GameView {
        let turn_banner = if let Some(winner) = self.winner_name() {
            format!("Partida terminada: {}", winner)
        } else if let Some(auction) = &self.auction {
            format!(
                "Subasta de {}: decide {}",
                self.assets[auction.asset_id].name, self.players[auction.current_bidder].name
            )
        } else {
            let current = &self.players[self.current_player];
            format!("Turno de {} ({})", current.name, current.kind.label())
        };

        let status = self.status_message();
        let bank_summary = format!(
            "Banco: {} casas disponibles y {} hoteles disponibles.",
            self.bank_houses, self.bank_hotels
        );
        let auction = self.auction.as_ref().map(|auction| AuctionView {
            summary: self.auction_summary(auction),
        });

        let board = self
            .spaces
            .iter()
            .map(|space| self.space_view(space))
            .collect();

        let players = self
            .players
            .iter()
            .enumerate()
            .map(|(player_id, player)| {
                let assets = self.player_assets(player_id);
                let cards = player.chance_jail_cards + player.chest_jail_cards;
                let status = if player.bankrupt {
                    "Bancarrota".to_string()
                } else if player.in_jail {
                    format!("Carcel ({}/3)", player.jail_turns)
                } else {
                    "Activo".to_string()
                };
                let summary = format!(
                    "{} [{}] | ${} | patrimonio ~${} | Pos {} | {} props | {} cartas | {}",
                    player.name,
                    player.kind.label(),
                    player.cash.max(0),
                    self.player_estimated_net_worth(player_id),
                    player.position,
                    assets.len(),
                    cards,
                    status
                );
                PlayerView { summary }
            })
            .collect();

        let tokens = self
            .players
            .iter()
            .map(|player| TokenView {
                short_name: player.short_name.clone(),
                position: player.position,
                bankrupt: player.bankrupt,
            })
            .collect();

        let managed_assets = if self.is_over() {
            Vec::new()
        } else {
            self.player_assets(self.current_player)
                .into_iter()
                .map(|asset_id| ManagedAssetView {
                    id: asset_id,
                    summary: self.asset_summary(asset_id),
                    can_build: self.can_build_asset(asset_id),
                    can_sell_building: self.can_sell_building(asset_id),
                    can_mortgage: self.can_mortgage_asset(asset_id),
                    can_unmortgage: self.can_unmortgage_asset(asset_id),
                })
                .collect()
        };

        let actions = self.action_availability();
        let log_start = self.log.len().saturating_sub(24);
        let log = self.log[log_start..].join("\n");

        GameView {
            turn_banner,
            status,
            bank_summary,
            auction,
            board,
            tokens,
            players,
            managed_assets,
            actions,
            can_trade: self.can_open_trade(),
            log,
        }
    }

    pub fn choose_ai_action(&self) -> Option<Action> {
        if self.is_over() {
            return None;
        }

        if let Some(auction) = &self.auction {
            let bidder = auction.current_bidder;
            if self.players[bidder].kind != PlayerType::AI {
                return None;
            }
            return Some(self.choose_ai_auction_action(auction));
        }

        if self.players[self.current_player].kind != PlayerType::AI {
            return None;
        }

        let player_id = self.current_player;
        let player = &self.players[player_id];

        if let Some(asset_id) = self.pending_purchase {
            let price = self.assets[asset_id].price;
            let reserve = if self.purchase_completes_group(player_id, asset_id) {
                100
            } else {
                250
            };
            let should_buy = player.cash >= price
                || player.cash - price >= reserve
                || self.player_liquidity(player_id) >= price;

            return Some(if should_buy {
                Action::BuyCurrentProperty
            } else {
                Action::SkipPurchase
            });
        }

        if self.jail_decision_pending {
            if player.chance_jail_cards + player.chest_jail_cards > 0 {
                return Some(Action::UseJailCard);
            }

            if player.jail_turns >= 2 && self.player_liquidity(player_id) >= JAIL_FINE {
                return Some(Action::PayJailFine);
            }

            return Some(Action::RollDice);
        }

        if let Some(asset_id) = self.best_build_option(player_id) {
            return Some(Action::Build(asset_id));
        }

        if let Some(asset_id) = self.best_unmortgage_option(player_id) {
            return Some(Action::Unmortgage(asset_id));
        }

        if !self.turn_has_rolled || self.extra_roll_available {
            return Some(Action::RollDice);
        }

        Some(Action::EndTurn)
    }

    pub fn apply_action(&mut self, action: Action) {
        if self.is_over() {
            return;
        }

        self.animation_events.clear();

        if self.auction.is_some() {
            match action {
                Action::AuctionBid(increment) => self.auction_bid(increment),
                Action::AuctionPass => self.auction_pass(),
                _ => {}
            }
            self.trim_log();
            if self.auction.is_none()
                && !self.is_over()
                && self.players[self.current_player].bankrupt
            {
                self.advance_to_next_player();
            }
            return;
        }

        match action {
            Action::RollDice => self.roll_dice(),
            Action::BuyCurrentProperty => self.buy_pending_property(),
            Action::SkipPurchase => self.skip_pending_property(),
            Action::EndTurn => self.end_turn(),
            Action::PayJailFine => self.pay_jail_fine(),
            Action::UseJailCard => self.use_jail_card(),
            Action::AuctionBid(_) | Action::AuctionPass => {}
            Action::Build(asset_id) => self.build_on_asset(asset_id),
            Action::SellBuilding(asset_id) => self.sell_building(asset_id),
            Action::Mortgage(asset_id) => self.mortgage_asset(asset_id),
            Action::Unmortgage(asset_id) => self.unmortgage_asset(asset_id),
        }

        self.trim_log();

        if !self.is_over() && self.auction.is_none() && self.players[self.current_player].bankrupt {
            self.advance_to_next_player();
        }
    }

    pub fn trade_partner_options(&self) -> Vec<TradePlayerOption> {
        if !self.can_open_trade() {
            return Vec::new();
        }

        self.active_player_ids()
            .into_iter()
            .filter(|player_id| *player_id != self.current_player)
            .map(|player_id| TradePlayerOption {
                id: player_id,
                label: format!(
                    "{} [{}] | ${}",
                    self.players[player_id].name,
                    self.players[player_id].kind.label(),
                    self.players[player_id].cash.max(0)
                ),
            })
            .collect()
    }

    pub fn trade_assets_for_current_player(&self) -> Vec<TradeAssetOption> {
        self.trade_assets_for_player(self.current_player)
    }

    pub fn trade_assets_for_player(&self, player_id: usize) -> Vec<TradeAssetOption> {
        if player_id >= self.players.len() || self.players[player_id].bankrupt {
            return Vec::new();
        }

        self.player_assets(player_id)
            .into_iter()
            .filter(|asset_id| self.asset_state[*asset_id].buildings == 0)
            .map(|asset_id| TradeAssetOption {
                id: asset_id,
                label: self.asset_summary(asset_id),
            })
            .collect()
    }

    pub fn propose_trade(&mut self, proposal: TradeProposal) {
        let proposer = self.current_player;

        if let Err(message) = self.validate_trade(proposer, proposal) {
            self.push_log(message);
            return;
        }

        if self.players[proposal.partner_id].kind == PlayerType::AI
            && !self.ai_accepts_trade(proposer, proposal)
        {
            self.push_log(format!(
                "{} rechaza el trato propuesto.",
                self.players[proposal.partner_id].name
            ));
            return;
        }

        let proposer_interest = proposal
            .requested_asset
            .map(|asset_id| self.trade_interest_due(asset_id))
            .unwrap_or(0);
        let partner_interest = proposal
            .offered_asset
            .map(|asset_id| self.trade_interest_due(asset_id))
            .unwrap_or(0);

        if !self.ensure_cash(proposer, proposal.proposer_cash + proposer_interest)
            || !self.ensure_cash(
                proposal.partner_id,
                proposal.partner_cash + partner_interest,
            )
        {
            self.push_log("El trato no puede cerrarse: falta liquidez para efectivo o intereses.");
            return;
        }

        self.players[proposer].cash -= proposal.proposer_cash;
        self.players[proposal.partner_id].cash += proposal.proposer_cash;
        self.players[proposal.partner_id].cash -= proposal.partner_cash;
        self.players[proposer].cash += proposal.partner_cash;

        if let Some(asset_id) = proposal.offered_asset {
            self.asset_state[asset_id].owner = Some(proposal.partner_id);
        }

        if let Some(asset_id) = proposal.requested_asset {
            self.asset_state[asset_id].owner = Some(proposer);
        }

        if proposer_interest > 0 {
            self.players[proposer].cash -= proposer_interest;
            self.push_log(format!(
                "{} abona ${} de interes por recibir una propiedad hipotecada.",
                self.players[proposer].name, proposer_interest
            ));
        }

        if partner_interest > 0 {
            self.players[proposal.partner_id].cash -= partner_interest;
            self.push_log(format!(
                "{} abona ${} de interes por recibir una propiedad hipotecada.",
                self.players[proposal.partner_id].name, partner_interest
            ));
        }

        let summary = self.trade_summary(proposer, proposal);
        self.push_log(summary);
    }

    fn start_turn(&mut self) {
        if self.is_over() {
            if let Some(winner) = self.winner_name() {
                self.push_log(format!("{} gana la partida.", winner));
            }
            return;
        }

        let player_name = self.players[self.current_player].name.clone();
        self.turn_has_rolled = false;
        self.extra_roll_available = false;
        self.consecutive_doubles = 0;
        self.pending_purchase = None;
        self.last_roll = None;
        self.auction = None;
        self.clear_landing_bonus();
        self.jail_decision_pending = self.players[self.current_player].in_jail;

        if self.jail_decision_pending {
            self.push_log(format!("{} comienza su turno en la carcel.", player_name));
        } else {
            self.push_log(format!("Comienza el turno de {}.", player_name));
        }
    }

    fn roll_dice(&mut self) {
        if self.pending_purchase.is_some() || self.auction.is_some() || self.is_over() {
            return;
        }

        if self.turn_has_rolled && !self.extra_roll_available && !self.jail_decision_pending {
            return;
        }

        let player_id = self.current_player;
        let player_name = self.players[player_id].name.clone();
        let (die_a, die_b) = self.rng.roll_dice();
        let total = (die_a + die_b) as usize;
        let rolled_doubles = die_a == die_b;
        self.last_roll = Some((die_a, die_b));
        self.turn_has_rolled = true;
        self.animation_events
            .push(AnimationEvent::DiceRoll { die_a, die_b });

        self.push_log(format!(
            "{} tira {} + {} = {}.",
            player_name, die_a, die_b, total
        ));

        if self.jail_decision_pending {
            self.resolve_jail_roll(total, rolled_doubles);
            return;
        }

        self.extra_roll_available = false;

        if rolled_doubles {
            self.consecutive_doubles += 1;
        } else {
            self.consecutive_doubles = 0;
        }

        if self.consecutive_doubles >= 3 {
            self.push_log(format!(
                "{} saco tres dobles seguidos y va a la carcel.",
                player_name
            ));
            self.send_current_player_to_jail();
            return;
        }

        self.move_current_player_by(total, true);

        if !self.players[player_id].bankrupt && !self.players[player_id].in_jail && rolled_doubles {
            self.extra_roll_available = true;
            self.push_log(format!(
                "{} saco dobles y puede volver a lanzar despues de gestionar.",
                player_name
            ));
        }
    }

    fn resolve_jail_roll(&mut self, total: usize, rolled_doubles: bool) {
        let player_id = self.current_player;
        let player_name = self.players[player_id].name.clone();
        self.jail_decision_pending = false;

        if rolled_doubles {
            self.players[player_id].in_jail = false;
            self.players[player_id].jail_turns = 0;
            self.push_log(format!(
                "{} sale de la carcel al sacar dobles.",
                player_name
            ));
            self.move_current_player_by(total, false);
            return;
        }

        self.players[player_id].jail_turns += 1;

        if self.players[player_id].jail_turns >= 3 {
            self.push_log(format!(
                "{} agota sus intentos y debe pagar la fianza.",
                player_name
            ));

            if self.ensure_cash(player_id, JAIL_FINE) {
                self.players[player_id].cash -= JAIL_FINE;
                self.players[player_id].in_jail = false;
                self.players[player_id].jail_turns = 0;
                self.push_log(format!(
                    "{} paga ${} y avanza {} casillas.",
                    player_name, JAIL_FINE, total
                ));
                self.move_current_player_by(total, false);
            } else {
                self.bankrupt_player(player_id, None, "fianza");
            }
        } else {
            self.push_log(format!(
                "{} sigue en la carcel ({} de 3 intentos).",
                player_name, self.players[player_id].jail_turns
            ));
        }
    }

    fn buy_pending_property(&mut self) {
        let Some(asset_id) = self.pending_purchase else {
            return;
        };

        let player_id = self.current_player;
        let price = self.assets[asset_id].price;
        let asset_name = self.assets[asset_id].name;
        if self.ensure_cash(player_id, price) {
            self.players[player_id].cash -= price;
            self.asset_state[asset_id].owner = Some(player_id);
            self.asset_state[asset_id].mortgaged = false;
            self.asset_state[asset_id].buildings = 0;
            self.pending_purchase = None;
            self.animation_events.push(AnimationEvent::CellPulse {
                position: self.assets[asset_id].board_index,
                style: CellPulseStyle::Purchase,
            });
            self.push_log(format!(
                "{} compra {} por ${}.",
                self.players[player_id].name, asset_name, price
            ));
        } else {
            self.pending_purchase = None;
            self.push_log(format!(
                "{} no consigue reunir ${} para {}. Se abre subasta.",
                self.players[player_id].name, price, asset_name
            ));
            self.start_property_auction(asset_id, player_id);
        }
    }

    fn skip_pending_property(&mut self) {
        let Some(asset_id) = self.pending_purchase.take() else {
            return;
        };

        self.push_log(format!(
            "{} deja pasar la compra de {}.",
            self.players[self.current_player].name, self.assets[asset_id].name
        ));
        self.start_property_auction(asset_id, self.current_player);
    }

    fn end_turn(&mut self) {
        if self.pending_purchase.is_some() || self.auction.is_some() || self.is_over() {
            return;
        }

        if !self.turn_has_rolled || self.extra_roll_available || self.jail_decision_pending {
            return;
        }

        self.advance_to_next_player();
    }

    fn pay_jail_fine(&mut self) {
        if !self.jail_decision_pending || self.auction.is_some() {
            return;
        }

        let player_id = self.current_player;
        if self.ensure_cash(player_id, JAIL_FINE) {
            self.players[player_id].cash -= JAIL_FINE;
            self.players[player_id].in_jail = false;
            self.players[player_id].jail_turns = 0;
            self.jail_decision_pending = false;
            self.push_log(format!(
                "{} paga la fianza de ${}.",
                self.players[player_id].name, JAIL_FINE
            ));
        } else {
            self.bankrupt_player(player_id, None, "fianza");
        }
    }

    fn use_jail_card(&mut self) {
        if !self.jail_decision_pending || self.auction.is_some() {
            return;
        }

        let player_id = self.current_player;
        if self.players[player_id].chance_jail_cards > 0 {
            self.players[player_id].chance_jail_cards -= 1;
            self.restore_jail_card(DeckKind::Chance);
        } else if self.players[player_id].chest_jail_cards > 0 {
            self.players[player_id].chest_jail_cards -= 1;
            self.restore_jail_card(DeckKind::CommunityChest);
        } else {
            return;
        }

        self.players[player_id].in_jail = false;
        self.players[player_id].jail_turns = 0;
        self.jail_decision_pending = false;
        self.push_log(format!(
            "{} usa una carta para salir de la carcel.",
            self.players[player_id].name
        ));
    }

    fn auction_bid(&mut self, increment: i32) {
        let Some(auction) = self.auction.clone() else {
            return;
        };

        let bidder = auction.current_bidder;
        let bid_increment = increment.max(1);
        let new_bid = if auction.highest_bid > 0 {
            auction.highest_bid + bid_increment
        } else {
            bid_increment
        };

        if self.player_liquidity(bidder) < new_bid {
            self.push_log(format!(
                "{} no puede sostener una puja de ${} y pasa.",
                self.players[bidder].name, new_bid
            ));
            self.auction_pass();
            return;
        }

        if let Some(active_auction) = self.auction.as_mut() {
            active_auction.highest_bid = new_bid;
            active_auction.highest_bidder = Some(bidder);
            active_auction.passed[bidder] = false;
        }

        self.push_log(format!(
            "{} lidera la subasta de {} con ${}.",
            self.players[bidder].name, self.assets[auction.asset_id].name, new_bid
        ));

        self.advance_auction_bidder();
    }

    fn auction_pass(&mut self) {
        let Some(auction) = self.auction.clone() else {
            return;
        };

        let bidder = auction.current_bidder;
        if let Some(active_auction) = self.auction.as_mut() {
            active_auction.passed[bidder] = true;
        }

        self.push_log(format!("{} pasa en la subasta.", self.players[bidder].name));
        self.advance_auction_bidder();
    }

    fn build_on_asset(&mut self, asset_id: usize) {
        if !self.can_build_asset(asset_id) {
            return;
        }

        let player_id = self.current_player;
        let (house_cost, prior_buildings) = match self.assets[asset_id].kind {
            AssetKind::Street { house_cost, .. } => {
                (house_cost, self.asset_state[asset_id].buildings)
            }
            _ => return,
        };

        if prior_buildings < 4 {
            self.bank_houses = self.bank_houses.saturating_sub(1);
        } else {
            self.bank_hotels = self.bank_hotels.saturating_sub(1);
            self.bank_houses = (self.bank_houses + 4).min(BANK_HOUSES_MAX);
        }

        self.players[player_id].cash -= house_cost;
        self.asset_state[asset_id].buildings += 1;
        self.push_log(format!(
            "{} construye en {} por ${}.",
            self.players[player_id].name, self.assets[asset_id].name, house_cost
        ));
    }

    fn sell_building(&mut self, asset_id: usize) {
        if !self.can_sell_building(asset_id) {
            return;
        }

        let player_id = self.current_player;
        let house_cost = match self.assets[asset_id].kind {
            AssetKind::Street { house_cost, .. } => house_cost,
            _ => return,
        };

        let buildings = self.asset_state[asset_id].buildings;
        if buildings == 5 {
            if self.bank_houses < 4 {
                self.push_log("El banco no tiene 4 casas libres para deshacer ese hotel.");
                return;
            }
            self.bank_hotels = (self.bank_hotels + 1).min(BANK_HOTELS_MAX);
            self.bank_houses -= 4;
            self.asset_state[asset_id].buildings = 4;
        } else {
            self.bank_houses = (self.bank_houses + 1).min(BANK_HOUSES_MAX);
            self.asset_state[asset_id].buildings -= 1;
        }

        self.players[player_id].cash += house_cost / 2;
        self.push_log(format!(
            "{} vende una mejora de {} por ${}.",
            self.players[player_id].name,
            self.assets[asset_id].name,
            house_cost / 2
        ));
    }

    fn mortgage_asset(&mut self, asset_id: usize) {
        if !self.can_mortgage_asset(asset_id) {
            return;
        }

        let player_id = self.current_player;
        let value = self.assets[asset_id].mortgage_value;
        self.asset_state[asset_id].mortgaged = true;
        self.players[player_id].cash += value;
        self.push_log(format!(
            "{} hipoteca {} por ${}.",
            self.players[player_id].name, self.assets[asset_id].name, value
        ));
    }

    fn unmortgage_asset(&mut self, asset_id: usize) {
        if !self.can_unmortgage_asset(asset_id) {
            return;
        }

        let player_id = self.current_player;
        let cost = self.unmortgage_cost(asset_id);
        self.players[player_id].cash -= cost;
        self.asset_state[asset_id].mortgaged = false;
        self.push_log(format!(
            "{} recupera {} por ${}.",
            self.players[player_id].name, self.assets[asset_id].name, cost
        ));
    }

    fn move_current_player_by(&mut self, amount: usize, collect_go: bool) {
        let player_id = self.current_player;
        let current_position = self.players[player_id].position;
        let raw_position = current_position + amount;
        let new_position = raw_position % BOARD_SIZE;
        let path = (1..=amount)
            .map(|step| (current_position + step) % BOARD_SIZE)
            .collect();
        self.animation_events
            .push(AnimationEvent::TokenMove { player_id, path });

        if collect_go && raw_position >= BOARD_SIZE {
            self.players[player_id].cash += PASS_GO_BONUS;
            self.push_log(format!(
                "{} pasa por Salida y cobra ${}.",
                self.players[player_id].name, PASS_GO_BONUS
            ));
        }

        self.players[player_id].position = new_position;
        self.resolve_landing(new_position, self.last_roll.map(|(a, b)| (a + b) as i32));
    }

    fn move_current_player_to(&mut self, position: usize, collect_go: bool) {
        let player_id = self.current_player;
        let current_position = self.players[player_id].position;
        let path = if position == current_position {
            Vec::new()
        } else if collect_go || position > current_position {
            (1..=forward_distance(current_position, position))
                .map(|step| (current_position + step) % BOARD_SIZE)
                .collect()
        } else {
            vec![position]
        };
        if !path.is_empty() {
            self.animation_events
                .push(AnimationEvent::TokenMove { player_id, path });
        }
        if collect_go && position < current_position {
            self.players[player_id].cash += PASS_GO_BONUS;
            self.push_log(format!(
                "{} pasa por Salida y cobra ${}.",
                self.players[player_id].name, PASS_GO_BONUS
            ));
        }
        self.players[player_id].position = position;
        self.resolve_landing(position, None);
    }

    fn resolve_landing(&mut self, position: usize, dice_total: Option<i32>) {
        let space = self.spaces[position].clone();
        self.animation_events.push(AnimationEvent::CellPulse {
            position,
            style: CellPulseStyle::Land,
        });
        self.push_log(format!(
            "{} cae en {}.",
            self.players[self.current_player].name, space.name
        ));

        match space.kind {
            SpaceKind::Go => {
                self.clear_landing_bonus();
                self.push_log("La casilla de Salida no tiene accion adicional.");
            }
            SpaceKind::Asset(asset_id) => self.handle_asset_landing(asset_id, dice_total),
            SpaceKind::Tax(amount) => {
                self.clear_landing_bonus();
                self.collect_payment(self.current_player, amount, None, space.name);
            }
            SpaceKind::Card(deck) => {
                self.clear_landing_bonus();
                self.draw_and_resolve_card(deck);
            }
            SpaceKind::Jail => {
                self.clear_landing_bonus();
                self.push_log("Visita la carcel sin quedar detenido.");
            }
            SpaceKind::FreeParking => {
                self.clear_landing_bonus();
                self.push_log("Parking libre: un respiro.");
            }
            SpaceKind::GoToJail => {
                self.clear_landing_bonus();
                self.push_log("La policia te envia directamente a la carcel.");
                self.send_current_player_to_jail();
            }
        }
    }

    fn handle_asset_landing(&mut self, asset_id: usize, dice_total: Option<i32>) {
        let rent_multiplier = std::mem::replace(&mut self.next_rent_multiplier, 1);
        let forced_utility_roll = self.next_forced_utility_roll.take();

        let state = &self.asset_state[asset_id];
        let owner = state.owner;
        if owner.is_none() {
            self.pending_purchase = Some(asset_id);
            self.push_log(format!(
                "{} esta libre por ${}.",
                self.assets[asset_id].name, self.assets[asset_id].price
            ));
            return;
        }

        let owner = owner.expect("owner exists");
        if owner == self.current_player {
            self.push_log("Es una propiedad propia.");
            return;
        }

        if self.asset_state[asset_id].mortgaged {
            self.push_log(format!(
                "{} esta hipotecada y no cobra alquiler.",
                self.assets[asset_id].name
            ));
            return;
        }

        let rent = match (forced_utility_roll, self.assets[asset_id].kind) {
            (Some((roll, multiplier)), AssetKind::Utility) => roll * multiplier,
            _ => self.asset_rent(asset_id, owner, dice_total.unwrap_or(0)) * rent_multiplier.max(1),
        };

        self.push_log(format!(
            "{} debe pagar ${} a {}.",
            self.players[self.current_player].name, rent, self.players[owner].name
        ));
        self.collect_payment(
            self.current_player,
            rent,
            Some(owner),
            self.assets[asset_id].name,
        );
    }

    fn draw_and_resolve_card(&mut self, deck: DeckKind) {
        let (card_index, card) = self.draw_card(deck);
        self.push_log(format!("{}: {}", deck.label(), card.text));

        match card.effect {
            CardEffect::MoveTo(position) => {
                let collect_go =
                    position < self.players[self.current_player].position || position == 0;
                self.move_current_player_to(position, collect_go);
            }
            CardEffect::MoveRelative(offset) => {
                self.move_current_player_relative(offset);
            }
            CardEffect::MoveToNearestRailroad { double_rent } => {
                let asset_id = self
                    .find_next_asset(self.players[self.current_player].position, |kind| {
                        matches!(kind, AssetKind::Railroad)
                    });
                if double_rent {
                    self.next_rent_multiplier = 2;
                }
                let target = self.assets[asset_id].board_index;
                let collect_go = target < self.players[self.current_player].position;
                self.move_current_player_to(target, collect_go);
            }
            CardEffect::MoveToNearestUtility => {
                let asset_id = self
                    .find_next_asset(self.players[self.current_player].position, |kind| {
                        matches!(kind, AssetKind::Utility)
                    });
                let (die_a, die_b) = self.rng.roll_dice();
                let total = (die_a + die_b) as i32;
                self.next_forced_utility_roll = Some((total, 10));
                self.push_log(format!(
                    "La carta de servicio usa una tirada de {} + {} = {} para el posible alquiler.",
                    die_a, die_b, total
                ));
                let target = self.assets[asset_id].board_index;
                let collect_go = target < self.players[self.current_player].position;
                self.move_current_player_to(target, collect_go);
            }
            CardEffect::Collect(amount) => {
                self.players[self.current_player].cash += amount;
                self.push_log(format!(
                    "{} cobra ${}.",
                    self.players[self.current_player].name, amount
                ));
            }
            CardEffect::Pay(amount) => {
                self.collect_payment(self.current_player, amount, None, card.text);
            }
            CardEffect::CollectFromEach(amount) => {
                let others: Vec<usize> = self
                    .active_player_ids()
                    .into_iter()
                    .filter(|player_id| *player_id != self.current_player)
                    .collect();
                for other in others {
                    if !self.players[other].bankrupt {
                        self.collect_payment(other, amount, Some(self.current_player), "carta");
                    }
                }
            }
            CardEffect::PayEach(amount) => {
                let others: Vec<usize> = self
                    .active_player_ids()
                    .into_iter()
                    .filter(|player_id| *player_id != self.current_player)
                    .collect();
                for other in others {
                    if self.players[self.current_player].bankrupt {
                        break;
                    }
                    self.collect_payment(self.current_player, amount, Some(other), "carta");
                }
            }
            CardEffect::Repairs {
                per_house,
                per_hotel,
            } => {
                let (houses, hotels) = self.player_building_counts(self.current_player);
                let total = houses * per_house + hotels * per_hotel;
                if total > 0 {
                    self.collect_payment(self.current_player, total, None, "reparaciones");
                } else {
                    self.push_log("No hay edificios que reparar.");
                }
            }
            CardEffect::GoToJail => self.send_current_player_to_jail(),
            CardEffect::GetOutOfJail(source_deck) => {
                match source_deck {
                    DeckKind::Chance => self.players[self.current_player].chance_jail_cards += 1,
                    DeckKind::CommunityChest => {
                        self.players[self.current_player].chest_jail_cards += 1
                    }
                }
                self.mark_jail_card_taken(source_deck, card_index);
                self.push_log(format!(
                    "{} guarda una carta para salir de la carcel.",
                    self.players[self.current_player].name
                ));
            }
        }
    }

    fn draw_card(&mut self, deck: DeckKind) -> (usize, Card) {
        let len = match deck {
            DeckKind::Chance => self.chance_cards.len(),
            DeckKind::CommunityChest => self.chest_cards.len(),
        };

        let mut index = match deck {
            DeckKind::Chance => self.chance_index,
            DeckKind::CommunityChest => self.chest_index,
        };

        for _ in 0..len {
            let available = match deck {
                DeckKind::Chance => self.chance_available[index],
                DeckKind::CommunityChest => self.chest_available[index],
            };

            if available {
                let card = match deck {
                    DeckKind::Chance => self.chance_cards[index].clone(),
                    DeckKind::CommunityChest => self.chest_cards[index].clone(),
                };

                let next_index = (index + 1) % len;
                match deck {
                    DeckKind::Chance => self.chance_index = next_index,
                    DeckKind::CommunityChest => self.chest_index = next_index,
                }
                return (index, card);
            }

            index = (index + 1) % len;
        }

        unreachable!("there is always at least one available card")
    }

    fn mark_jail_card_taken(&mut self, deck: DeckKind, card_index: usize) {
        match deck {
            DeckKind::Chance => self.chance_available[card_index] = false,
            DeckKind::CommunityChest => self.chest_available[card_index] = false,
        }
    }

    fn restore_jail_card(&mut self, deck: DeckKind) {
        let (cards, available) = match deck {
            DeckKind::Chance => (&self.chance_cards, &mut self.chance_available),
            DeckKind::CommunityChest => (&self.chest_cards, &mut self.chest_available),
        };

        for (index, card) in cards.iter().enumerate() {
            if matches!(card.effect, CardEffect::GetOutOfJail(_)) && !available[index] {
                available[index] = true;
                return;
            }
        }
    }

    fn send_current_player_to_jail(&mut self) {
        let player_id = self.current_player;
        let from_position = self.players[player_id].position;
        if from_position != 10 {
            self.animation_events.push(AnimationEvent::TokenMove {
                player_id,
                path: vec![10],
            });
        }
        let player_name = {
            let player = &mut self.players[self.current_player];
            player.position = 10;
            player.in_jail = true;
            player.jail_turns = 0;
            player.name.clone()
        };
        self.pending_purchase = None;
        self.extra_roll_available = false;
        self.jail_decision_pending = false;
        self.consecutive_doubles = 0;
        self.clear_landing_bonus();
        self.animation_events.push(AnimationEvent::CellPulse {
            position: 10,
            style: CellPulseStyle::Jail,
        });
        self.push_log(format!("{} entra en la carcel.", player_name));
    }

    fn move_current_player_relative(&mut self, offset: isize) {
        let player_id = self.current_player;
        let current_position = self.players[player_id].position;
        let steps = offset.unsigned_abs();
        let path: Vec<usize> = if offset >= 0 {
            (1..=steps)
                .map(|step| (current_position + step) % BOARD_SIZE)
                .collect()
        } else {
            (1..=steps)
                .map(|step| (current_position + BOARD_SIZE - (step % BOARD_SIZE)) % BOARD_SIZE)
                .collect()
        };

        if !path.is_empty() {
            self.animation_events
                .push(AnimationEvent::TokenMove { player_id, path });
        }

        let next = (current_position as isize + offset).rem_euclid(BOARD_SIZE as isize) as usize;
        self.players[player_id].position = next;
        self.resolve_landing(next, None);
    }

    fn collect_payment(
        &mut self,
        player_id: usize,
        amount: i32,
        creditor: Option<usize>,
        reason: &str,
    ) -> bool {
        if amount <= 0 || self.players[player_id].bankrupt {
            return true;
        }

        if self.ensure_cash(player_id, amount) {
            self.players[player_id].cash -= amount;
            if let Some(other) = creditor {
                self.players[other].cash += amount;
            }

            self.push_log(format!(
                "{} paga ${} por {}.",
                self.players[player_id].name, amount, reason
            ));
            true
        } else {
            let remaining_cash = self.players[player_id].cash.max(0);
            if let Some(other) = creditor {
                self.players[other].cash += remaining_cash;
            }
            self.players[player_id].cash = 0;
            self.bankrupt_player(player_id, creditor, reason);
            false
        }
    }

    fn ensure_cash(&mut self, player_id: usize, required_amount: i32) -> bool {
        if self.players[player_id].cash >= required_amount {
            return true;
        }

        self.auto_raise_cash(player_id, required_amount);
        self.players[player_id].cash >= required_amount
    }

    fn auto_raise_cash(&mut self, player_id: usize, required_amount: i32) {
        while self.players[player_id].cash < required_amount {
            if let Some(asset_id) = self.best_building_to_sell(player_id) {
                let house_cost = match self.assets[asset_id].kind {
                    AssetKind::Street { house_cost, .. } => house_cost,
                    _ => 0,
                };

                let buildings = self.asset_state[asset_id].buildings;
                if buildings == 5 {
                    if self.bank_houses < 4 {
                        break;
                    }
                    self.bank_hotels = (self.bank_hotels + 1).min(BANK_HOTELS_MAX);
                    self.bank_houses -= 4;
                    self.asset_state[asset_id].buildings = 4;
                } else {
                    self.bank_houses = (self.bank_houses + 1).min(BANK_HOUSES_MAX);
                    self.asset_state[asset_id].buildings -= 1;
                }

                self.players[player_id].cash += house_cost / 2;
                self.push_log(format!(
                    "{} vende una mejora de {} para reunir efectivo.",
                    self.players[player_id].name, self.assets[asset_id].name
                ));
                continue;
            }

            if let Some(asset_id) = self.best_asset_to_mortgage(player_id) {
                self.asset_state[asset_id].mortgaged = true;
                self.players[player_id].cash += self.assets[asset_id].mortgage_value;
                self.push_log(format!(
                    "{} hipoteca {} para cubrir pagos.",
                    self.players[player_id].name, self.assets[asset_id].name
                ));
                continue;
            }

            break;
        }
    }

    fn bankrupt_player(&mut self, player_id: usize, creditor: Option<usize>, reason: &str) {
        if self.players[player_id].bankrupt {
            return;
        }

        self.push_log(format!(
            "{} entra en bancarrota por {}.",
            self.players[player_id].name, reason
        ));

        self.return_all_jail_cards(player_id);

        let player_assets = self.player_assets(player_id);
        for asset_id in player_assets {
            self.clear_asset_improvements(asset_id);

            if let Some(new_owner) = creditor {
                self.asset_state[asset_id].owner = Some(new_owner);
                if self.asset_state[asset_id].mortgaged {
                    let interest = self.trade_interest_due(asset_id);
                    if self.ensure_cash(new_owner, interest) {
                        self.players[new_owner].cash -= interest;
                        self.push_log(format!(
                            "{} paga ${} de interes por recibir {} hipotecada.",
                            self.players[new_owner].name, interest, self.assets[asset_id].name
                        ));
                    } else {
                        self.push_log(format!(
                            "{} recibe {} hipotecada sin poder pagar el interes inmediato.",
                            self.players[new_owner].name, self.assets[asset_id].name
                        ));
                    }
                }
            } else {
                self.asset_state[asset_id].owner = None;
                self.asset_state[asset_id].mortgaged = false;
                self.bank_auction_queue.push(asset_id);
            }
        }

        self.players[player_id].bankrupt = true;
        self.players[player_id].cash = 0;
        self.players[player_id].in_jail = false;
        self.players[player_id].jail_turns = 0;
        self.pending_purchase = None;
        self.extra_roll_available = false;
        self.jail_decision_pending = false;
        self.clear_landing_bonus();
        self.auction = None;
        if creditor.is_none() {
            self.start_next_bank_auction();
        }
    }

    fn clear_asset_improvements(&mut self, asset_id: usize) {
        let buildings = self.asset_state[asset_id].buildings;
        if buildings == 0 {
            return;
        }

        if buildings == 5 {
            self.bank_hotels = (self.bank_hotels + 1).min(BANK_HOTELS_MAX);
        } else {
            self.bank_houses = (self.bank_houses + buildings).min(BANK_HOUSES_MAX);
        }

        self.asset_state[asset_id].buildings = 0;
    }

    fn return_all_jail_cards(&mut self, player_id: usize) {
        while self.players[player_id].chance_jail_cards > 0 {
            self.players[player_id].chance_jail_cards -= 1;
            self.restore_jail_card(DeckKind::Chance);
        }
        while self.players[player_id].chest_jail_cards > 0 {
            self.players[player_id].chest_jail_cards -= 1;
            self.restore_jail_card(DeckKind::CommunityChest);
        }
    }

    fn advance_to_next_player(&mut self) {
        if self.is_over() {
            return;
        }

        let next_player = self
            .next_active_player_after(self.current_player)
            .unwrap_or(self.current_player);
        self.current_player = next_player;
        self.start_turn();
    }

    fn next_active_player_after(&self, player_id: usize) -> Option<usize> {
        for offset in 1..=self.players.len() {
            let next = (player_id + offset) % self.players.len();
            if !self.players[next].bankrupt {
                return Some(next);
            }
        }
        None
    }

    fn active_player_ids(&self) -> Vec<usize> {
        self.players
            .iter()
            .enumerate()
            .filter_map(|(index, player)| (!player.bankrupt).then_some(index))
            .collect()
    }

    fn winner_name(&self) -> Option<String> {
        let active = self.active_player_ids();
        if active.len() == 1 {
            Some(self.players[active[0]].name.clone())
        } else {
            None
        }
    }

    fn action_availability(&self) -> ActionAvailability {
        if self.is_over() {
            return ActionAvailability::default();
        }

        if let Some(auction) = &self.auction {
            let bidder = auction.current_bidder;
            if self.players[bidder].bankrupt {
                return ActionAvailability::default();
            }

            return ActionAvailability {
                auction_bid_10: self.player_liquidity(bidder)
                    >= self.projected_bid_total(auction, 10),
                auction_bid_50: self.player_liquidity(bidder)
                    >= self.projected_bid_total(auction, 50),
                auction_bid_100: self.player_liquidity(bidder)
                    >= self.projected_bid_total(auction, 100),
                auction_pass: true,
                ..ActionAvailability::default()
            };
        }

        let player = &self.players[self.current_player];
        let mut availability = ActionAvailability {
            roll: self.pending_purchase.is_none()
                && (self.jail_decision_pending
                    || !self.turn_has_rolled
                    || self.extra_roll_available),
            buy: self.pending_purchase.is_some(),
            skip_purchase: self.pending_purchase.is_some(),
            end_turn: self.pending_purchase.is_none()
                && self.turn_has_rolled
                && !self.extra_roll_available
                && !self.jail_decision_pending,
            pay_jail: self.jail_decision_pending && !player.bankrupt,
            use_jail_card: self.jail_decision_pending
                && (player.chance_jail_cards + player.chest_jail_cards > 0),
            ..ActionAvailability::default()
        };

        if player.bankrupt {
            availability = ActionAvailability::default();
        }

        availability
    }

    fn status_message(&self) -> String {
        if let Some(winner) = self.winner_name() {
            return format!("{} domina el tablero.", winner);
        }

        if let Some(auction) = &self.auction {
            return self.auction_summary(auction);
        }

        let player = &self.players[self.current_player];

        if let Some(asset_id) = self.pending_purchase {
            return format!(
                "{} puede comprar {} por ${} o dejarla libre para subasta.",
                player.name, self.assets[asset_id].name, self.assets[asset_id].price
            );
        }

        if self.jail_decision_pending {
            return format!(
                "{} esta en la carcel: lanza para dobles, paga ${} o usa una carta.",
                player.name, JAIL_FINE
            );
        }

        if !self.turn_has_rolled {
            return format!(
                "{} puede negociar, gestionar propiedades o lanzar los dados.",
                player.name
            );
        }

        if self.extra_roll_available {
            return format!(
                "{} saco dobles y puede volver a lanzar tras gestionar.",
                player.name
            );
        }

        format!(
            "{} puede negociar, gestionar propiedades o cerrar el turno.",
            player.name
        )
    }

    fn space_view(&self, space: &SpaceData) -> SpaceView {
        let details = match space.kind {
            SpaceKind::Go => "Cobra $200 al pasar.".to_string(),
            SpaceKind::Asset(asset_id) => self.asset_space_details(asset_id),
            SpaceKind::Tax(amount) => format!("Impuesto ${}.", amount),
            SpaceKind::Card(deck) => format!("Roba carta de {}.", deck.label()),
            SpaceKind::Jail => "Solo visita.".to_string(),
            SpaceKind::FreeParking => "Descanso.".to_string(),
            SpaceKind::GoToJail => "Vas directo a la carcel.".to_string(),
        };
        let short_details = match space.kind {
            SpaceKind::Asset(asset_id) => self.asset_short_details(asset_id),
            _ => String::new(),
        };

        SpaceView {
            name: space.name.to_string(),
            short_details,
            details,
        }
    }

    fn asset_space_details(&self, asset_id: usize) -> String {
        let asset = &self.assets[asset_id];
        let state = &self.asset_state[asset_id];
        let owner = state
            .owner
            .map(|index| self.players[index].name.clone())
            .unwrap_or_else(|| "Libre".to_string());
        let mortgage = if state.mortgaged { " | hipotecada" } else { "" };

        match asset.kind {
            AssetKind::Street {
                color,
                house_cost,
                rents,
            } => format!(
                "{} | ${} | {} | {} | renta ${} | casa ${}{}",
                owner,
                asset.price,
                color.label(),
                building_label(state.buildings),
                rents[state.buildings as usize],
                house_cost,
                mortgage
            ),
            AssetKind::Railroad => format!(
                "{} | Ferrocarril | ${} | renta base $25{}",
                owner, asset.price, mortgage
            ),
            AssetKind::Utility => format!(
                "{} | Servicio | ${} | 4x/10x dados{}",
                owner, asset.price, mortgage
            ),
        }
    }

    fn asset_short_details(&self, asset_id: usize) -> String {
        let state = &self.asset_state[asset_id];
        let asset = &self.assets[asset_id];
        let owner_tag = state
            .owner
            .map(|i| self.players[i].short_name.clone())
            .unwrap_or_default();
        let price = format!("${}", asset.price);
        if owner_tag.is_empty() {
            price
        } else {
            format!("{} {}", price, owner_tag)
        }
    }

    pub fn space_card(&self, space_index: usize) -> SpaceCardView {
        let space = &self.spaces[space_index];
        match space.kind {
            SpaceKind::Asset(asset_id) => {
                let asset = &self.assets[asset_id];
                let state = &self.asset_state[asset_id];
                let owner = state.owner.map(|i| self.players[i].name.clone());
                let color_css = match &asset.kind {
                    AssetKind::Street { color, .. } => color_group_css(*color).to_string(),
                    AssetKind::Railroad => "board-rail".to_string(),
                    AssetKind::Utility => "board-utility".to_string(),
                };
                let kind_label = match &asset.kind {
                    AssetKind::Street { color, .. } => color.label().to_string(),
                    AssetKind::Railroad => "Ferrocarril".to_string(),
                    AssetKind::Utility => "Servicio".to_string(),
                };
                let mut rent_table = Vec::new();
                match &asset.kind {
                    AssetKind::Street { rents, .. } => {
                        rent_table.push(("Solar solo".to_string(), rents[0]));
                        rent_table.push(("1 casa".to_string(), rents[1]));
                        rent_table.push(("2 casas".to_string(), rents[2]));
                        rent_table.push(("3 casas".to_string(), rents[3]));
                        rent_table.push(("4 casas".to_string(), rents[4]));
                        rent_table.push(("Hotel".to_string(), rents[5]));
                    }
                    AssetKind::Railroad => {
                        rent_table.push(("1 estación".to_string(), 25));
                        rent_table.push(("2 estaciones".to_string(), 50));
                        rent_table.push(("3 estaciones".to_string(), 100));
                        rent_table.push(("4 estaciones".to_string(), 200));
                    }
                    AssetKind::Utility => {
                        rent_table.push(("1 servicio".to_string(), 4));
                        rent_table.push(("2 servicios".to_string(), 10));
                    }
                }
                let house_cost = match &asset.kind {
                    AssetKind::Street { house_cost, .. } => Some(*house_cost),
                    _ => None,
                };
                SpaceCardView::Property(PropertyCardView {
                    name: asset.name.to_string(),
                    kind_label,
                    color_css,
                    price: asset.price,
                    mortgage_value: asset.mortgage_value,
                    owner,
                    mortgaged: state.mortgaged,
                    buildings: state.buildings,
                    rent_table,
                    house_cost,
                })
            }
            _ => SpaceCardView::NonProperty {
                name: space.name.to_string(),
                description: self.space_view(space).details,
            },
        }
    }

    fn asset_summary(&self, asset_id: usize) -> String {
        let asset = &self.assets[asset_id];
        let state = &self.asset_state[asset_id];
        let mortgage_label = if state.mortgaged {
            format!(
                "hipotecada (${}/{})",
                asset.mortgage_value,
                self.unmortgage_cost(asset_id)
            )
        } else {
            format!("sin hipoteca (valor ${})", asset.mortgage_value)
        };

        match asset.kind {
            AssetKind::Street {
                color,
                house_cost,
                rents,
            } => format!(
                "{} | {} | {} | renta ${} | casa ${} | {}",
                asset.name,
                color.label(),
                building_label(state.buildings),
                rents[state.buildings as usize],
                house_cost,
                mortgage_label
            ),
            AssetKind::Railroad => format!("{} | ferrocarril | {}", asset.name, mortgage_label),
            AssetKind::Utility => format!("{} | servicio | {}", asset.name, mortgage_label),
        }
    }

    fn can_build_asset(&self, asset_id: usize) -> bool {
        if self.auction.is_some() || self.pending_purchase.is_some() || self.is_over() {
            return false;
        }

        self.can_build_asset_for_player(self.current_player, asset_id)
    }

    fn can_build_asset_for_player(&self, player_id: usize, asset_id: usize) -> bool {
        if self.players[player_id].bankrupt {
            return false;
        }

        let asset = &self.assets[asset_id];
        let state = &self.asset_state[asset_id];
        if state.owner != Some(player_id) || state.mortgaged {
            return false;
        }

        let AssetKind::Street {
            color, house_cost, ..
        } = asset.kind
        else {
            return false;
        };

        if state.buildings >= 5 || self.players[player_id].cash < house_cost {
            return false;
        }

        if state.buildings < 4 && self.bank_houses == 0 {
            return false;
        }

        if state.buildings == 4 && self.bank_hotels == 0 {
            return false;
        }

        let group_assets = self.assets_in_group(color);
        if group_assets
            .iter()
            .any(|other| self.asset_state[*other].owner != Some(player_id))
        {
            return false;
        }

        if group_assets
            .iter()
            .any(|other| self.asset_state[*other].mortgaged)
        {
            return false;
        }

        let min_buildings = group_assets
            .iter()
            .map(|other| self.asset_state[*other].buildings)
            .min()
            .unwrap_or(0);

        state.buildings == min_buildings
    }

    fn can_sell_building(&self, asset_id: usize) -> bool {
        if self.auction.is_some() || self.is_over() {
            return false;
        }

        self.can_sell_building_for_player(self.current_player, asset_id)
    }

    fn can_sell_building_for_player(&self, player_id: usize, asset_id: usize) -> bool {
        let asset = &self.assets[asset_id];
        let state = &self.asset_state[asset_id];
        if state.owner != Some(player_id) || state.buildings == 0 {
            return false;
        }

        let AssetKind::Street { color, .. } = asset.kind else {
            return false;
        };

        if state.buildings == 5 && self.bank_houses < 4 {
            return false;
        }

        let group_assets = self.assets_in_group(color);
        let max_buildings = group_assets
            .iter()
            .map(|other| self.asset_state[*other].buildings)
            .max()
            .unwrap_or(0);
        state.buildings == max_buildings
    }

    fn can_mortgage_asset(&self, asset_id: usize) -> bool {
        if self.auction.is_some() || self.is_over() {
            return false;
        }

        self.can_mortgage_asset_for_player(self.current_player, asset_id)
    }

    fn can_mortgage_asset_for_player(&self, player_id: usize, asset_id: usize) -> bool {
        let state = &self.asset_state[asset_id];
        if state.owner != Some(player_id) || state.mortgaged {
            return false;
        }

        match self.assets[asset_id].kind {
            AssetKind::Street { color, .. } => {
                let group_assets = self.assets_in_group(color);
                group_assets
                    .iter()
                    .all(|other| self.asset_state[*other].buildings == 0)
            }
            AssetKind::Railroad | AssetKind::Utility => true,
        }
    }

    fn can_unmortgage_asset(&self, asset_id: usize) -> bool {
        if self.auction.is_some() || self.is_over() {
            return false;
        }

        let state = &self.asset_state[asset_id];
        state.owner == Some(self.current_player)
            && state.mortgaged
            && self.players[self.current_player].cash >= self.unmortgage_cost(asset_id)
    }

    fn unmortgage_cost(&self, asset_id: usize) -> i32 {
        let mortgage = self.assets[asset_id].mortgage_value;
        mortgage + self.percent_of(mortgage, MORTGAGE_TRANSFER_INTEREST_PERCENT)
    }

    fn assets_in_group(&self, color: ColorGroup) -> Vec<usize> {
        self.assets
            .iter()
            .enumerate()
            .filter_map(|(asset_id, asset)| match asset.kind {
                AssetKind::Street {
                    color: asset_color, ..
                } if asset_color == color => Some(asset_id),
                _ => None,
            })
            .collect()
    }

    fn asset_rent(&self, asset_id: usize, owner: usize, dice_total: i32) -> i32 {
        let asset = &self.assets[asset_id];
        let state = &self.asset_state[asset_id];

        match asset.kind {
            AssetKind::Street { color, rents, .. } => {
                let base_rent = rents[state.buildings as usize];
                if state.buildings == 0
                    && self
                        .assets_in_group(color)
                        .iter()
                        .all(|other| self.asset_state[*other].owner == Some(owner))
                {
                    base_rent * 2
                } else {
                    base_rent
                }
            }
            AssetKind::Railroad => {
                let count = self
                    .assets
                    .iter()
                    .enumerate()
                    .filter(|(other_id, asset)| {
                        matches!(asset.kind, AssetKind::Railroad)
                            && self.asset_state[*other_id].owner == Some(owner)
                    })
                    .count();
                25 * (1 << count.saturating_sub(1))
            }
            AssetKind::Utility => {
                let count = self
                    .assets
                    .iter()
                    .enumerate()
                    .filter(|(other_id, asset)| {
                        matches!(asset.kind, AssetKind::Utility)
                            && self.asset_state[*other_id].owner == Some(owner)
                    })
                    .count();
                (if count >= 2 { 10 } else { 4 }) * dice_total.max(0)
            }
        }
    }

    fn player_assets(&self, player_id: usize) -> Vec<usize> {
        self.asset_state
            .iter()
            .enumerate()
            .filter_map(|(asset_id, state)| (state.owner == Some(player_id)).then_some(asset_id))
            .collect()
    }

    fn player_liquidity(&self, player_id: usize) -> i32 {
        let mut value = self.players[player_id].cash;
        for asset_id in self.player_assets(player_id) {
            if self.asset_state[asset_id].owner == Some(player_id)
                && !self.asset_state[asset_id].mortgaged
            {
                value += self.assets[asset_id].mortgage_value;
            }
            value += self.building_liquidation_value(asset_id);
        }
        value
    }

    fn purchase_completes_group(&self, player_id: usize, asset_id: usize) -> bool {
        match self.assets[asset_id].kind {
            AssetKind::Street { color, .. } => self
                .assets_in_group(color)
                .iter()
                .filter(|other| **other != asset_id)
                .all(|other| self.asset_state[*other].owner == Some(player_id)),
            _ => false,
        }
    }

    fn player_building_counts(&self, player_id: usize) -> (i32, i32) {
        let mut houses = 0;
        let mut hotels = 0;
        for asset_id in self.player_assets(player_id) {
            let buildings = self.asset_state[asset_id].buildings;
            if buildings == 5 {
                hotels += 1;
            } else {
                houses += i32::from(buildings);
            }
        }
        (houses, hotels)
    }

    fn player_estimated_net_worth(&self, player_id: usize) -> i32 {
        let mut total = self.players[player_id].cash.max(0);
        for asset_id in self.player_assets(player_id) {
            total += self.asset_value_for_player(player_id, asset_id, None);
        }
        total.max(0)
    }

    fn best_build_option(&self, player_id: usize) -> Option<usize> {
        let reserve = 250;
        self.player_assets(player_id)
            .into_iter()
            .filter(|asset_id| self.can_build_asset_for_player(player_id, *asset_id))
            .filter(|asset_id| {
                let build_cost = match self.assets[*asset_id].kind {
                    AssetKind::Street { house_cost, .. } => house_cost,
                    _ => 0,
                };
                self.players[player_id].cash - build_cost >= reserve
            })
            .min_by_key(|asset_id| {
                let buildings = self.asset_state[*asset_id].buildings;
                let position = self.assets[*asset_id].board_index;
                (buildings, position)
            })
    }

    fn best_unmortgage_option(&self, player_id: usize) -> Option<usize> {
        let reserve = 300;
        self.player_assets(player_id)
            .into_iter()
            .filter(|asset_id| self.asset_state[*asset_id].mortgaged)
            .filter(|asset_id| {
                self.players[player_id].cash - self.unmortgage_cost(*asset_id) >= reserve
            })
            .min_by_key(|asset_id| self.unmortgage_cost(*asset_id))
    }

    fn best_building_to_sell(&self, player_id: usize) -> Option<usize> {
        self.player_assets(player_id)
            .into_iter()
            .filter(|asset_id| self.can_sell_building_for_player(player_id, *asset_id))
            .max_by_key(|asset_id| {
                let buildings = self.asset_state[*asset_id].buildings;
                let house_cost = match self.assets[*asset_id].kind {
                    AssetKind::Street { house_cost, .. } => house_cost,
                    _ => 0,
                };
                (buildings, house_cost)
            })
    }

    fn best_asset_to_mortgage(&self, player_id: usize) -> Option<usize> {
        self.player_assets(player_id)
            .into_iter()
            .filter(|asset_id| self.can_mortgage_asset_for_player(player_id, *asset_id))
            .max_by_key(|asset_id| self.assets[*asset_id].mortgage_value)
    }

    fn building_liquidation_value(&self, asset_id: usize) -> i32 {
        let AssetKind::Street { house_cost, .. } = self.assets[asset_id].kind else {
            return 0;
        };

        let buildings = self.asset_state[asset_id].buildings;
        match buildings {
            0 => 0,
            1..=4 => (house_cost / 2) * i32::from(buildings),
            5 => {
                if self.bank_houses >= 4 {
                    (house_cost / 2) * 5
                } else {
                    0
                }
            }
            _ => 0,
        }
    }

    fn can_open_trade(&self) -> bool {
        !self.is_over()
            && self.auction.is_none()
            && self.pending_purchase.is_none()
            && !self.players[self.current_player].bankrupt
            && self.players[self.current_player].kind == PlayerType::Human
            && self.active_player_ids().len() > 1
    }

    fn validate_trade(&self, proposer: usize, proposal: TradeProposal) -> Result<(), String> {
        if !self.can_open_trade() {
            return Err("No se puede negociar en este momento.".to_string());
        }

        if proposal.partner_id == proposer
            || proposal.partner_id >= self.players.len()
            || self.players[proposal.partner_id].bankrupt
        {
            return Err("El socio del trato no es valido.".to_string());
        }

        if proposal.proposer_cash < 0 || proposal.partner_cash < 0 {
            return Err("Los importes del trato deben ser positivos.".to_string());
        }

        if proposal.offered_asset.is_none()
            && proposal.requested_asset.is_none()
            && proposal.proposer_cash == 0
            && proposal.partner_cash == 0
        {
            return Err("El trato no intercambia nada.".to_string());
        }

        if let Some(asset_id) = proposal.offered_asset {
            if self.asset_state.get(asset_id).and_then(|state| state.owner) != Some(proposer) {
                return Err("La propiedad ofrecida no pertenece al jugador actual.".to_string());
            }
            if self.asset_state[asset_id].buildings > 0 {
                return Err("No se puede negociar una propiedad con edificios encima.".to_string());
            }
        }

        if let Some(asset_id) = proposal.requested_asset {
            if self.asset_state.get(asset_id).and_then(|state| state.owner)
                != Some(proposal.partner_id)
            {
                return Err("La propiedad solicitada no pertenece al otro jugador.".to_string());
            }
            if self.asset_state[asset_id].buildings > 0 {
                return Err("No se puede negociar una propiedad con edificios encima.".to_string());
            }
        }

        let proposer_interest = proposal
            .requested_asset
            .map(|asset_id| self.trade_interest_due(asset_id))
            .unwrap_or(0);
        let partner_interest = proposal
            .offered_asset
            .map(|asset_id| self.trade_interest_due(asset_id))
            .unwrap_or(0);

        if self.player_liquidity(proposer) < proposal.proposer_cash + proposer_interest {
            return Err("El jugador actual no puede cubrir su parte del trato.".to_string());
        }

        if self.player_liquidity(proposal.partner_id) < proposal.partner_cash + partner_interest {
            return Err("El otro jugador no puede cubrir su parte del trato.".to_string());
        }

        Ok(())
    }

    fn ai_accepts_trade(&self, proposer: usize, proposal: TradeProposal) -> bool {
        let simulation = SimulatedTrade { proposer, proposal };
        let before = self.estimated_trade_value(proposal.partner_id, None);
        let after = self.estimated_trade_value(proposal.partner_id, Some(simulation));
        after >= before + 25
    }

    fn estimated_trade_value(&self, player_id: usize, simulation: Option<SimulatedTrade>) -> i32 {
        let mut value = self.players[player_id].cash.max(0);

        if let Some(simulation) = simulation {
            if player_id == simulation.proposer {
                value = (value - simulation.proposal.proposer_cash
                    + simulation.proposal.partner_cash)
                    .max(0);
            } else if player_id == simulation.proposal.partner_id {
                value = (value + simulation.proposal.proposer_cash
                    - simulation.proposal.partner_cash)
                    .max(0);
            }
        }

        for asset_id in 0..self.assets.len() {
            if self.simulated_owner(asset_id, simulation) == Some(player_id) {
                value += self.asset_value_for_player(player_id, asset_id, simulation);
            }
        }

        value.max(0)
    }

    fn simulated_owner(
        &self,
        asset_id: usize,
        simulation: Option<SimulatedTrade>,
    ) -> Option<usize> {
        let Some(simulation) = simulation else {
            return self.asset_state[asset_id].owner;
        };

        if simulation.proposal.offered_asset == Some(asset_id) {
            Some(simulation.proposal.partner_id)
        } else if simulation.proposal.requested_asset == Some(asset_id) {
            Some(simulation.proposer)
        } else {
            self.asset_state[asset_id].owner
        }
    }

    fn asset_value_for_player(
        &self,
        player_id: usize,
        asset_id: usize,
        simulation: Option<SimulatedTrade>,
    ) -> i32 {
        if self.simulated_owner(asset_id, simulation) != Some(player_id) {
            return 0;
        }

        let asset = &self.assets[asset_id];
        let state = &self.asset_state[asset_id];
        let mut value = asset.price;

        match asset.kind {
            AssetKind::Street {
                color, house_cost, ..
            } => {
                value += house_cost * building_cost_units(state.buildings);
                let owned = self.simulated_group_count(player_id, color, simulation);
                if self.simulated_group_control(player_id, color, simulation) {
                    value += 120 + house_cost * 2;
                } else {
                    value += owned as i32 * 35;
                }
            }
            AssetKind::Railroad => {
                value += self.simulated_special_count(player_id, simulation, |kind| {
                    matches!(kind, AssetKind::Railroad)
                }) as i32
                    * 30;
            }
            AssetKind::Utility => {
                if self.simulated_special_count(player_id, simulation, |kind| {
                    matches!(kind, AssetKind::Utility)
                }) >= 2
                {
                    value += 60;
                }
            }
        }

        if state.mortgaged {
            value -= self.unmortgage_cost(asset_id) / 2;
        }

        value.max(0)
    }

    fn simulated_group_count(
        &self,
        player_id: usize,
        color: ColorGroup,
        simulation: Option<SimulatedTrade>,
    ) -> usize {
        self.assets_in_group(color)
            .into_iter()
            .filter(|asset_id| self.simulated_owner(*asset_id, simulation) == Some(player_id))
            .count()
    }

    fn simulated_group_control(
        &self,
        player_id: usize,
        color: ColorGroup,
        simulation: Option<SimulatedTrade>,
    ) -> bool {
        self.assets_in_group(color)
            .into_iter()
            .all(|asset_id| self.simulated_owner(asset_id, simulation) == Some(player_id))
    }

    fn simulated_special_count<F>(
        &self,
        player_id: usize,
        simulation: Option<SimulatedTrade>,
        matcher: F,
    ) -> usize
    where
        F: Fn(AssetKind) -> bool,
    {
        self.assets
            .iter()
            .enumerate()
            .filter(|(asset_id, asset)| {
                matcher(asset.kind)
                    && self.simulated_owner(*asset_id, simulation) == Some(player_id)
            })
            .count()
    }

    fn trade_interest_due(&self, asset_id: usize) -> i32 {
        if self.asset_state[asset_id].mortgaged {
            self.percent_of(
                self.assets[asset_id].mortgage_value,
                MORTGAGE_TRANSFER_INTEREST_PERCENT,
            )
        } else {
            0
        }
    }

    fn trade_summary(&self, proposer: usize, proposal: TradeProposal) -> String {
        let mut parts = Vec::new();

        if let Some(asset_id) = proposal.offered_asset {
            parts.push(format!(
                "{} entrega {}",
                self.players[proposer].name, self.assets[asset_id].name
            ));
        }

        if let Some(asset_id) = proposal.requested_asset {
            parts.push(format!(
                "{} entrega {}",
                self.players[proposal.partner_id].name, self.assets[asset_id].name
            ));
        }

        if proposal.proposer_cash > 0 {
            parts.push(format!(
                "{} paga ${}",
                self.players[proposer].name, proposal.proposer_cash
            ));
        }

        if proposal.partner_cash > 0 {
            parts.push(format!(
                "{} paga ${}",
                self.players[proposal.partner_id].name, proposal.partner_cash
            ));
        }

        format!("Trato cerrado: {}.", parts.join(", "))
    }

    fn choose_ai_auction_action(&self, auction: &AuctionState) -> Action {
        let bidder = auction.current_bidder;
        let max_bid = self.ai_max_bid_for_asset(bidder, auction.asset_id);
        let next_required = self.projected_bid_total(auction, 10);

        if max_bid < next_required {
            Action::AuctionPass
        } else {
            Action::AuctionBid(next_required - auction.highest_bid)
        }
    }

    fn ai_max_bid_for_asset(&self, player_id: usize, asset_id: usize) -> i32 {
        let intrinsic = self.asset_value_for_auction(player_id, asset_id);
        let reserve = if self.purchase_completes_group(player_id, asset_id) {
            100
        } else {
            250
        };
        let liquidity_cap = (self.player_liquidity(player_id) - reserve).max(0);
        intrinsic.min(liquidity_cap).max(0)
    }

    fn asset_value_for_auction(&self, player_id: usize, asset_id: usize) -> i32 {
        let asset = &self.assets[asset_id];
        let mut value = asset.price;

        match asset.kind {
            AssetKind::Street {
                color, house_cost, ..
            } => {
                let owned = self
                    .assets_in_group(color)
                    .into_iter()
                    .filter(|other| self.asset_state[*other].owner == Some(player_id))
                    .count();
                value += owned as i32 * 35;
                if self.purchase_completes_group(player_id, asset_id) {
                    value += 120 + house_cost * 2;
                }
            }
            AssetKind::Railroad => {
                let owned = self
                    .assets
                    .iter()
                    .enumerate()
                    .filter(|(other_id, asset)| {
                        matches!(asset.kind, AssetKind::Railroad)
                            && self.asset_state[*other_id].owner == Some(player_id)
                    })
                    .count();
                value += owned as i32 * 35;
            }
            AssetKind::Utility => {
                let owned = self
                    .assets
                    .iter()
                    .enumerate()
                    .filter(|(other_id, asset)| {
                        matches!(asset.kind, AssetKind::Utility)
                            && self.asset_state[*other_id].owner == Some(player_id)
                    })
                    .count();
                if owned >= 1 {
                    value += 50;
                }
            }
        }

        value
    }

    fn start_property_auction(&mut self, asset_id: usize, landed_player: usize) {
        let current_bidder = self
            .next_active_player_after(landed_player)
            .unwrap_or(landed_player);
        let mut passed = vec![false; self.players.len()];
        for (player_id, player) in self.players.iter().enumerate() {
            if player.bankrupt {
                passed[player_id] = true;
            }
        }

        self.auction = Some(AuctionState {
            asset_id,
            highest_bid: 0,
            highest_bidder: None,
            current_bidder,
            passed,
        });
        self.animation_events.push(AnimationEvent::CellPulse {
            position: self.assets[asset_id].board_index,
            style: CellPulseStyle::Auction,
        });
        self.push_log(format!(
            "Comienza la subasta de {}.",
            self.assets[asset_id].name
        ));
    }

    fn projected_bid_total(&self, auction: &AuctionState, increment: i32) -> i32 {
        if auction.highest_bid > 0 {
            auction.highest_bid + increment.max(1)
        } else {
            increment.max(1)
        }
    }

    fn advance_auction_bidder(&mut self) {
        let Some(auction) = self.auction.clone() else {
            return;
        };

        for offset in 1..=self.players.len() {
            let next = (auction.current_bidder + offset) % self.players.len();
            if !auction.passed[next]
                && !self.players[next].bankrupt
                && Some(next) != auction.highest_bidder
            {
                if let Some(active_auction) = self.auction.as_mut() {
                    active_auction.current_bidder = next;
                }
                return;
            }
        }

        if let Some(winner) = auction.highest_bidder {
            self.finalize_auction(winner, auction.asset_id, auction.highest_bid);
        } else {
            self.push_log(format!(
                "La subasta de {} termina sin ofertas.",
                self.assets[auction.asset_id].name
            ));
            self.auction = None;
            self.start_next_bank_auction();
        }
    }

    fn finalize_auction(&mut self, winner: usize, asset_id: usize, bid: i32) {
        self.auction = None;
        if bid <= 0 {
            self.start_next_bank_auction();
            return;
        }

        if !self.ensure_cash(winner, bid) {
            self.push_log(format!(
                "{} gana la subasta de {} pero no puede pagarla.",
                self.players[winner].name, self.assets[asset_id].name
            ));
            self.start_next_bank_auction();
            return;
        }

        self.players[winner].cash -= bid;
        self.asset_state[asset_id].owner = Some(winner);
        self.asset_state[asset_id].mortgaged = false;
        self.asset_state[asset_id].buildings = 0;
        self.push_log(format!(
            "{} gana la subasta de {} por ${}.",
            self.players[winner].name, self.assets[asset_id].name, bid
        ));
        self.start_next_bank_auction();
    }

    fn auction_summary(&self, auction: &AuctionState) -> String {
        let leader = auction
            .highest_bidder
            .map(|player_id| {
                format!(
                    "{} con ${}",
                    self.players[player_id].name, auction.highest_bid
                )
            })
            .unwrap_or_else(|| "sin pujas todavia".to_string());

        format!(
            "Subasta de {} | lider: {} | turno de {} | siguiente minima: ${}",
            self.assets[auction.asset_id].name,
            leader,
            self.players[auction.current_bidder].name,
            self.projected_bid_total(auction, 10)
        )
    }

    fn start_next_bank_auction(&mut self) {
        if self.auction.is_some() {
            return;
        }

        if let Some(asset_id) = self.bank_auction_queue.pop() {
            self.start_property_auction(asset_id, self.current_player);
            self.push_log("La banca liquida otra propiedad del jugador quebrado.");
        }
    }

    fn find_next_asset<F>(&self, from_position: usize, matcher: F) -> usize
    where
        F: Fn(AssetKind) -> bool,
    {
        for step in 1..=BOARD_SIZE {
            let position = (from_position + step) % BOARD_SIZE;
            if let SpaceKind::Asset(asset_id) = self.spaces[position].kind {
                if matcher(self.assets[asset_id].kind) {
                    return asset_id;
                }
            }
        }

        unreachable!("there is always a matching asset on the board")
    }

    fn percent_of(&self, amount: i32, percent: i32) -> i32 {
        (amount * percent + 99) / 100
    }

    fn clear_landing_bonus(&mut self) {
        self.next_rent_multiplier = 1;
        self.next_forced_utility_roll = None;
    }

    fn push_log<S: Into<String>>(&mut self, message: S) {
        self.log.push(message.into());
        self.trim_log();
    }

    fn trim_log(&mut self) {
        if self.log.len() > MAX_LOG_LINES {
            let keep_from = self.log.len() - MAX_LOG_LINES;
            self.log.drain(0..keep_from);
        }
    }
}

fn building_cost_units(buildings: u8) -> i32 {
    match buildings {
        0 => 0,
        1..=5 => i32::from(buildings),
        _ => 0,
    }
}

fn forward_distance(from: usize, to: usize) -> usize {
    if to >= from {
        to - from
    } else {
        BOARD_SIZE - from + to
    }
}

fn color_group_css(color: ColorGroup) -> &'static str {
    match color {
        ColorGroup::Brown => "board-brown",
        ColorGroup::LightBlue => "board-light-blue",
        ColorGroup::Pink => "board-pink",
        ColorGroup::Orange => "board-orange",
        ColorGroup::Red => "board-red",
        ColorGroup::Yellow => "board-yellow",
        ColorGroup::Green => "board-green",
        ColorGroup::DarkBlue => "board-dark-blue",
    }
}

fn building_label(buildings: u8) -> String {
    match buildings {
        0 => "sin construir".to_string(),
        1 => "1 casa".to_string(),
        2 => "2 casas".to_string(),
        3 => "3 casas".to_string(),
        4 => "4 casas".to_string(),
        _ => "hotel".to_string(),
    }
}

fn build_spaces() -> Vec<SpaceData> {
    vec![
        SpaceData {
            index: 0,
            name: "Salida",
            kind: SpaceKind::Go,
        },
        SpaceData {
            index: 1,
            name: "Solar Cobre",
            kind: SpaceKind::Asset(0),
        },
        SpaceData {
            index: 2,
            name: "Caja comunal",
            kind: SpaceKind::Card(DeckKind::CommunityChest),
        },
        SpaceData {
            index: 3,
            name: "Avenida Arcilla",
            kind: SpaceKind::Asset(1),
        },
        SpaceData {
            index: 4,
            name: "Impuesto sobre ingresos",
            kind: SpaceKind::Tax(200),
        },
        SpaceData {
            index: 5,
            name: "Ferrocarril Norte",
            kind: SpaceKind::Asset(2),
        },
        SpaceData {
            index: 6,
            name: "Paseo Celeste",
            kind: SpaceKind::Asset(3),
        },
        SpaceData {
            index: 7,
            name: "Suerte",
            kind: SpaceKind::Card(DeckKind::Chance),
        },
        SpaceData {
            index: 8,
            name: "Bulevar Brisa",
            kind: SpaceKind::Asset(4),
        },
        SpaceData {
            index: 9,
            name: "Plaza Nube",
            kind: SpaceKind::Asset(5),
        },
        SpaceData {
            index: 10,
            name: "Carcel / Visita",
            kind: SpaceKind::Jail,
        },
        SpaceData {
            index: 11,
            name: "Jardin Rosa",
            kind: SpaceKind::Asset(6),
        },
        SpaceData {
            index: 12,
            name: "Compania de Agua",
            kind: SpaceKind::Asset(7),
        },
        SpaceData {
            index: 13,
            name: "Sendero Coral",
            kind: SpaceKind::Asset(8),
        },
        SpaceData {
            index: 14,
            name: "Avenida Lila",
            kind: SpaceKind::Asset(9),
        },
        SpaceData {
            index: 15,
            name: "Ferrocarril Este",
            kind: SpaceKind::Asset(10),
        },
        SpaceData {
            index: 16,
            name: "Mercado Naranja",
            kind: SpaceKind::Asset(11),
        },
        SpaceData {
            index: 17,
            name: "Caja comunal",
            kind: SpaceKind::Card(DeckKind::CommunityChest),
        },
        SpaceData {
            index: 18,
            name: "Puerto Naranja",
            kind: SpaceKind::Asset(12),
        },
        SpaceData {
            index: 19,
            name: "Gran Via Naranja",
            kind: SpaceKind::Asset(13),
        },
        SpaceData {
            index: 20,
            name: "Parking libre",
            kind: SpaceKind::FreeParking,
        },
        SpaceData {
            index: 21,
            name: "Paseo Carmesi",
            kind: SpaceKind::Asset(14),
        },
        SpaceData {
            index: 22,
            name: "Suerte",
            kind: SpaceKind::Card(DeckKind::Chance),
        },
        SpaceData {
            index: 23,
            name: "Teatro Carmesi",
            kind: SpaceKind::Asset(15),
        },
        SpaceData {
            index: 24,
            name: "Avenida Rubi",
            kind: SpaceKind::Asset(16),
        },
        SpaceData {
            index: 25,
            name: "Ferrocarril Sur",
            kind: SpaceKind::Asset(17),
        },
        SpaceData {
            index: 26,
            name: "Parque Dorado",
            kind: SpaceKind::Asset(18),
        },
        SpaceData {
            index: 27,
            name: "Bulevar Sol",
            kind: SpaceKind::Asset(19),
        },
        SpaceData {
            index: 28,
            name: "Compania Electrica",
            kind: SpaceKind::Asset(20),
        },
        SpaceData {
            index: 29,
            name: "Jardin Miel",
            kind: SpaceKind::Asset(21),
        },
        SpaceData {
            index: 30,
            name: "Ve a la carcel",
            kind: SpaceKind::GoToJail,
        },
        SpaceData {
            index: 31,
            name: "Alameda Esmeralda",
            kind: SpaceKind::Asset(22),
        },
        SpaceData {
            index: 32,
            name: "Plaza Jade",
            kind: SpaceKind::Asset(23),
        },
        SpaceData {
            index: 33,
            name: "Caja comunal",
            kind: SpaceKind::Card(DeckKind::CommunityChest),
        },
        SpaceData {
            index: 34,
            name: "Bosque Imperial",
            kind: SpaceKind::Asset(24),
        },
        SpaceData {
            index: 35,
            name: "Ferrocarril Oeste",
            kind: SpaceKind::Asset(25),
        },
        SpaceData {
            index: 36,
            name: "Suerte",
            kind: SpaceKind::Card(DeckKind::Chance),
        },
        SpaceData {
            index: 37,
            name: "Paseo Zafiro",
            kind: SpaceKind::Asset(26),
        },
        SpaceData {
            index: 38,
            name: "Impuesto de lujo",
            kind: SpaceKind::Tax(100),
        },
        SpaceData {
            index: 39,
            name: "Avenida Corona",
            kind: SpaceKind::Asset(27),
        },
    ]
}

fn build_assets() -> Vec<AssetData> {
    vec![
        street(
            1,
            "Solar Cobre",
            60,
            ColorGroup::Brown,
            50,
            [2, 10, 30, 90, 160, 250],
        ),
        street(
            3,
            "Avenida Arcilla",
            60,
            ColorGroup::Brown,
            50,
            [4, 20, 60, 180, 320, 450],
        ),
        railroad(5, "Ferrocarril Norte"),
        street(
            6,
            "Paseo Celeste",
            100,
            ColorGroup::LightBlue,
            50,
            [6, 30, 90, 270, 400, 550],
        ),
        street(
            8,
            "Bulevar Brisa",
            100,
            ColorGroup::LightBlue,
            50,
            [6, 30, 90, 270, 400, 550],
        ),
        street(
            9,
            "Plaza Nube",
            120,
            ColorGroup::LightBlue,
            50,
            [8, 40, 100, 300, 450, 600],
        ),
        street(
            11,
            "Jardin Rosa",
            140,
            ColorGroup::Pink,
            100,
            [10, 50, 150, 450, 625, 750],
        ),
        utility(12, "Compania de Agua"),
        street(
            13,
            "Sendero Coral",
            140,
            ColorGroup::Pink,
            100,
            [10, 50, 150, 450, 625, 750],
        ),
        street(
            14,
            "Avenida Lila",
            160,
            ColorGroup::Pink,
            100,
            [12, 60, 180, 500, 700, 900],
        ),
        railroad(15, "Ferrocarril Este"),
        street(
            16,
            "Mercado Naranja",
            180,
            ColorGroup::Orange,
            100,
            [14, 70, 200, 550, 750, 950],
        ),
        street(
            18,
            "Puerto Naranja",
            180,
            ColorGroup::Orange,
            100,
            [14, 70, 200, 550, 750, 950],
        ),
        street(
            19,
            "Gran Via Naranja",
            200,
            ColorGroup::Orange,
            100,
            [16, 80, 220, 600, 800, 1000],
        ),
        street(
            21,
            "Paseo Carmesi",
            220,
            ColorGroup::Red,
            150,
            [18, 90, 250, 700, 875, 1050],
        ),
        street(
            23,
            "Teatro Carmesi",
            220,
            ColorGroup::Red,
            150,
            [18, 90, 250, 700, 875, 1050],
        ),
        street(
            24,
            "Avenida Rubi",
            240,
            ColorGroup::Red,
            150,
            [20, 100, 300, 750, 925, 1100],
        ),
        railroad(25, "Ferrocarril Sur"),
        street(
            26,
            "Parque Dorado",
            260,
            ColorGroup::Yellow,
            150,
            [22, 110, 330, 800, 975, 1150],
        ),
        street(
            27,
            "Bulevar Sol",
            260,
            ColorGroup::Yellow,
            150,
            [22, 110, 330, 800, 975, 1150],
        ),
        utility(28, "Compania Electrica"),
        street(
            29,
            "Jardin Miel",
            280,
            ColorGroup::Yellow,
            150,
            [24, 120, 360, 850, 1025, 1200],
        ),
        street(
            31,
            "Alameda Esmeralda",
            300,
            ColorGroup::Green,
            200,
            [26, 130, 390, 900, 1100, 1275],
        ),
        street(
            32,
            "Plaza Jade",
            300,
            ColorGroup::Green,
            200,
            [26, 130, 390, 900, 1100, 1275],
        ),
        street(
            34,
            "Bosque Imperial",
            320,
            ColorGroup::Green,
            200,
            [28, 150, 450, 1000, 1200, 1400],
        ),
        railroad(35, "Ferrocarril Oeste"),
        street(
            37,
            "Paseo Zafiro",
            350,
            ColorGroup::DarkBlue,
            200,
            [35, 175, 500, 1100, 1300, 1500],
        ),
        street(
            39,
            "Avenida Corona",
            400,
            ColorGroup::DarkBlue,
            200,
            [50, 200, 600, 1400, 1700, 2000],
        ),
    ]
}

fn street(
    board_index: usize,
    name: &'static str,
    price: i32,
    color: ColorGroup,
    house_cost: i32,
    rents: [i32; 6],
) -> AssetData {
    AssetData {
        board_index,
        name,
        price,
        mortgage_value: price / 2,
        kind: AssetKind::Street {
            color,
            house_cost,
            rents,
        },
    }
}

fn railroad(board_index: usize, name: &'static str) -> AssetData {
    AssetData {
        board_index,
        name,
        price: 200,
        mortgage_value: 100,
        kind: AssetKind::Railroad,
    }
}

fn utility(board_index: usize, name: &'static str) -> AssetData {
    AssetData {
        board_index,
        name,
        price: 150,
        mortgage_value: 75,
        kind: AssetKind::Utility,
    }
}

fn build_chance_cards() -> Vec<Card> {
    vec![
        Card {
            text: "Avanza hasta Salida.",
            effect: CardEffect::MoveTo(0),
        },
        Card {
            text: "Avanza hasta Avenida Rubi.",
            effect: CardEffect::MoveTo(24),
        },
        Card {
            text: "Avanza hasta Jardin Rosa.",
            effect: CardEffect::MoveTo(11),
        },
        Card {
            text: "Avanza hasta el ferrocarril mas cercano y paga el doble si esta ocupado.",
            effect: CardEffect::MoveToNearestRailroad { double_rent: true },
        },
        Card {
            text: "Avanza hasta el ferrocarril mas cercano y paga el doble si esta ocupado.",
            effect: CardEffect::MoveToNearestRailroad { double_rent: true },
        },
        Card {
            text: "Avanza hasta la compania de servicio mas cercana.",
            effect: CardEffect::MoveToNearestUtility,
        },
        Card {
            text: "La banca te paga un dividendo de $50.",
            effect: CardEffect::Collect(50),
        },
        Card {
            text: "Conserva esta carta para salir de la carcel.",
            effect: CardEffect::GetOutOfJail(DeckKind::Chance),
        },
        Card {
            text: "Retrocede tres casillas.",
            effect: CardEffect::MoveRelative(-3),
        },
        Card {
            text: "Ve a la carcel.",
            effect: CardEffect::GoToJail,
        },
        Card {
            text: "Haz reparaciones generales: $25 por casa y $100 por hotel.",
            effect: CardEffect::Repairs {
                per_house: 25,
                per_hotel: 100,
            },
        },
        Card {
            text: "Haz un viaje hasta Ferrocarril Norte.",
            effect: CardEffect::MoveTo(5),
        },
        Card {
            text: "Da un paseo hasta Avenida Corona.",
            effect: CardEffect::MoveTo(39),
        },
        Card {
            text: "Has sido elegido presidente de la junta: paga $50 a cada jugador.",
            effect: CardEffect::PayEach(50),
        },
        Card {
            text: "Vence tu prestamo de edificio: cobra $150.",
            effect: CardEffect::Collect(150),
        },
        Card {
            text: "Concurso de palabras cruzadas: cobra $100.",
            effect: CardEffect::Collect(100),
        },
    ]
}

fn build_community_chest_cards() -> Vec<Card> {
    vec![
        Card {
            text: "Avanza hasta Salida.",
            effect: CardEffect::MoveTo(0),
        },
        Card {
            text: "Error del banco a tu favor: cobra $200.",
            effect: CardEffect::Collect(200),
        },
        Card {
            text: "Paga honorarios medicos de $50.",
            effect: CardEffect::Pay(50),
        },
        Card {
            text: "Venta de acciones: cobra $50.",
            effect: CardEffect::Collect(50),
        },
        Card {
            text: "Conserva esta carta para salir de la carcel.",
            effect: CardEffect::GetOutOfJail(DeckKind::CommunityChest),
        },
        Card {
            text: "Ve a la carcel.",
            effect: CardEffect::GoToJail,
        },
        Card {
            text: "Noche de gala: cobra $50 de cada jugador.",
            effect: CardEffect::CollectFromEach(50),
        },
        Card {
            text: "Fondo de vacaciones: cobra $100.",
            effect: CardEffect::Collect(100),
        },
        Card {
            text: "Devolucion de impuestos: cobra $20.",
            effect: CardEffect::Collect(20),
        },
        Card {
            text: "Es tu cumpleanos: cobra $10 de cada jugador.",
            effect: CardEffect::CollectFromEach(10),
        },
        Card {
            text: "Madura tu seguro de vida: cobra $100.",
            effect: CardEffect::Collect(100),
        },
        Card {
            text: "Paga la factura del hospital: $100.",
            effect: CardEffect::Pay(100),
        },
        Card {
            text: "Paga tasas escolares de $50.",
            effect: CardEffect::Pay(50),
        },
        Card {
            text: "Recibes honorarios de consultoria de $25.",
            effect: CardEffect::Collect(25),
        },
        Card {
            text: "Reparaciones urbanas: $40 por casa y $115 por hotel.",
            effect: CardEffect::Repairs {
                per_house: 40,
                per_hotel: 115,
            },
        },
        Card {
            text: "Heredas $100.",
            effect: CardEffect::Collect(100),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn building_consumes_bank_houses() {
        let mut game = Game::new(GameConfig { humans: 2, ai: 0 }, 7);
        game.asset_state[0].owner = Some(0);
        game.asset_state[1].owner = Some(0);
        let houses_before = game.bank_houses;
        game.build_on_asset(0);
        assert_eq!(game.asset_state[0].buildings, 1);
        assert_eq!(game.bank_houses, houses_before - 1);
    }

    #[test]
    fn hotel_build_returns_houses_and_uses_hotel_supply() {
        let mut game = Game::new(GameConfig { humans: 2, ai: 0 }, 8);
        game.asset_state[0].owner = Some(0);
        game.asset_state[1].owner = Some(0);
        game.asset_state[0].buildings = 4;
        game.asset_state[1].buildings = 4;
        game.bank_houses = 0;
        let hotels_before = game.bank_hotels;
        game.build_on_asset(0);
        assert_eq!(game.asset_state[0].buildings, 5);
        assert_eq!(game.bank_hotels, hotels_before - 1);
        assert_eq!(game.bank_houses, 4);
    }

    #[test]
    fn auction_assigns_property_to_highest_bidder() {
        let mut game = Game::new(GameConfig { humans: 1, ai: 1 }, 9);
        game.start_property_auction(0, 0);
        game.auction_bid(10);
        game.auction_pass();
        assert_eq!(game.asset_state[0].owner, Some(1));
        assert_eq!(game.players[1].cash, START_CASH - 10);
    }

    #[test]
    fn community_chest_collects_from_each_player() {
        let mut game = Game::new(GameConfig { humans: 3, ai: 0 }, 10);
        game.chest_cards = vec![Card {
            text: "Cobra $10 de cada jugador.",
            effect: CardEffect::CollectFromEach(10),
        }];
        game.chest_available = vec![true];
        game.chest_index = 0;
        game.draw_and_resolve_card(DeckKind::CommunityChest);
        assert_eq!(game.players[0].cash, START_CASH + 20);
        assert_eq!(game.players[1].cash, START_CASH - 10);
        assert_eq!(game.players[2].cash, START_CASH - 10);
    }

    #[test]
    fn trade_transfers_property_and_cash() {
        let mut game = Game::new(GameConfig { humans: 2, ai: 0 }, 11);
        game.asset_state[0].owner = Some(0);
        game.propose_trade(TradeProposal {
            partner_id: 1,
            offered_asset: Some(0),
            requested_asset: None,
            proposer_cash: 0,
            partner_cash: 100,
        });
        assert_eq!(game.asset_state[0].owner, Some(1));
        assert_eq!(game.players[0].cash, START_CASH + 100);
        assert_eq!(game.players[1].cash, START_CASH - 100);
    }

    #[test]
    fn ai_prefers_buying_pending_property() {
        let mut game = Game::new(GameConfig { humans: 1, ai: 1 }, 12);
        game.current_player = 1;
        game.pending_purchase = Some(0);
        assert!(matches!(
            game.choose_ai_action(),
            Some(Action::BuyCurrentProperty)
        ));
    }
}
