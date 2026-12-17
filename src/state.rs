use bevy::prelude::*;

pub const LANE_WIDTH: f32 = 3.0;
pub const BIOME_SEGMENT_LENGTH: f32 = 540.0;
pub const RIFT_APPROACH_METERS: f32 = 45.0;
pub const FIXED_HZ: f64 = 120.0;
pub const INPUT_BUFFER_SECS: f32 = 0.15;
pub const JETPACK_DURATION: f32 = 5.5;
pub const JETPACK_ALTITUDE: f32 = 5.6;
pub const JETPACK_LANDING_INVULN: f32 = 1.4;
pub const CHRONOS_DURATION: f32 = 6.0;
pub const CHRONOS_SPEED_FACTOR: f32 = 0.64; // -36% speed
pub const RIFT_SPEED_BOOST: f32 = 1.12; // +12% speed
pub const HOVERBOARD_DURATION: f32 = 10.0;
pub const MAGNET_DURATION: f32 = 9.0;
pub const DOUBLE_SCORE_DURATION: f32 = 10.0;

#[inline]
pub fn lane_to_x(lane: i8) -> f32 {
    // Camera looks along +Z: screen-right is world -X.
    -(lane as f32) * LANE_WIDTH
}

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Menu,
    Playing,
    Paused,
    Garage,
    GameOver,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Biome {
    Forest,
    City,
    Cyberpunk,
}

impl Biome {
    pub fn from_distance(distance: f32) -> Self {
        let idx = ((distance.max(0.0) / BIOME_SEGMENT_LENGTH) as usize) % 3;
        match idx {
            0 => Biome::Forest,
            1 => Biome::City,
            _ => Biome::Cyberpunk,
        }
    }

    pub fn meters_to_rift(distance: f32) -> f32 {
        let into = distance.max(0.0) % BIOME_SEGMENT_LENGTH;
        (BIOME_SEGMENT_LENGTH - into).max(0.0)
    }

    pub fn is_rift_approach(distance: f32) -> bool {
        Self::meters_to_rift(distance) <= RIFT_APPROACH_METERS
    }

    pub fn name(self) -> &'static str {
        match self {
            Biome::Forest => "ORMAN",
            Biome::City => "SEHIR",
            Biome::Cyberpunk => "SIBERPUNK",
        }
    }

    pub fn sky_color(self) -> Color {
        match self {
            Biome::Forest => Color::srgb(0.14, 0.34, 0.42),
            Biome::City => Color::srgb(0.24, 0.14, 0.24),
            Biome::Cyberpunk => Color::srgb(0.03, 0.02, 0.09),
        }
    }

    pub fn fog_color(self) -> Color {
        match self {
            Biome::Forest => Color::srgb(0.22, 0.44, 0.42),
            Biome::City => Color::srgb(0.68, 0.34, 0.22),
            Biome::Cyberpunk => Color::srgb(0.08, 0.03, 0.18),
        }
    }

    pub fn sun_color(self) -> Color {
        match self {
            Biome::Forest => Color::srgb(1.0, 0.94, 0.78),
            Biome::City => Color::srgb(1.0, 0.62, 0.34),
            Biome::Cyberpunk => Color::srgb(0.45, 0.78, 1.0),
        }
    }

    pub fn ambient_color(self) -> Color {
        match self {
            Biome::Forest => Color::srgb(0.45, 0.68, 0.56),
            Biome::City => Color::srgb(0.55, 0.38, 0.44),
            Biome::Cyberpunk => Color::srgb(0.26, 0.16, 0.48),
        }
    }

    pub fn terrain_color(self) -> Color {
        match self {
            Biome::Forest => Color::srgb(0.10, 0.28, 0.14),
            Biome::City => Color::srgb(0.14, 0.15, 0.19),
            Biome::Cyberpunk => Color::srgb(0.05, 0.04, 0.11),
        }
    }

    pub fn lane_emissive(self) -> LinearRgba {
        match self {
            Biome::Forest => LinearRgba::new(0.4, 1.6, 0.7, 1.0),
            Biome::City => LinearRgba::new(2.2, 1.2, 0.3, 1.0),
            Biome::Cyberpunk => LinearRgba::new(0.2, 2.8, 3.4, 1.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObstacleKind {
    Blocker,
    Jump,
    Slide,
    Oncoming,
}

impl ObstacleKind {
    /// 0.2s Instant Readability HDR Emissive Telegraph Colors
    pub fn telegraph_emissive(self) -> LinearRgba {
        match self {
            ObstacleKind::Blocker => LinearRgba::new(3.8, 0.35, 0.35, 1.0),  // Red
            ObstacleKind::Jump => LinearRgba::new(3.6, 2.3, 0.2, 1.0),       // Amber-Gold
            ObstacleKind::Slide => LinearRgba::new(0.2, 3.0, 3.6, 1.0),      // Cyan
            ObstacleKind::Oncoming => LinearRgba::new(4.2, 0.4, 0.8, 1.0),   // Magenta-Red
        }
    }

    pub fn telegraph_color(self) -> Color {
        match self {
            ObstacleKind::Blocker => Color::srgb(0.98, 0.20, 0.22),
            ObstacleKind::Jump => Color::srgb(1.0, 0.74, 0.12),
            ObstacleKind::Slide => Color::srgb(0.14, 0.88, 1.0),
            ObstacleKind::Oncoming => Color::srgb(1.0, 0.22, 0.46),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerUpKind {
    Shield,
    Magnet,
    DoubleScore,
    Hoverboard,
    Chronos,
    Jetpack,
}

impl PowerUpKind {
    pub fn color(self) -> Color {
        match self {
            PowerUpKind::Shield => Color::srgb(0.18, 0.86, 1.0),
            PowerUpKind::Magnet => Color::srgb(1.0, 0.26, 0.56),
            PowerUpKind::DoubleScore => Color::srgb(1.0, 0.84, 0.16),
            PowerUpKind::Hoverboard => Color::srgb(0.22, 1.0, 0.52),
            PowerUpKind::Chronos => Color::srgb(0.68, 0.36, 1.0),
            PowerUpKind::Jetpack => Color::srgb(0.984, 0.573, 0.235), // #fb923c
        }
    }

    pub fn emissive(self) -> LinearRgba {
        let c = self.color().to_linear();
        LinearRgba::new(c.red * 3.2, c.green * 3.2, c.blue * 3.2, 1.0)
    }

    pub fn label(self) -> &'static str {
        match self {
            PowerUpKind::Shield => "KALKAN",
            PowerUpKind::Magnet => "MIKNATIS",
            PowerUpKind::DoubleScore => "2X PUAN",
            PowerUpKind::Hoverboard => "KAYKAY",
            PowerUpKind::Chronos => "CHRONOS",
            PowerUpKind::Jetpack => "JETPACK",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CostumeSpec {
    pub name: &'static str,
    pub price: u32,
    pub jacket: Color,
    pub pants: Color,
    pub accent: Color,
    pub gear: Color,
    pub skin: Color,
    pub accent_emissive: LinearRgba,
    pub metallic: f32,
}

pub const COSTUMES: [CostumeSpec; 6] = [
    CostumeSpec {
        name: "Orman Kasifi",
        price: 0,
        jacket: Color::srgb(0.10, 0.68, 0.68),
        pants: Color::srgb(0.16, 0.18, 0.22),
        accent: Color::srgb(0.98, 0.52, 0.16),
        gear: Color::srgb(0.24, 0.16, 0.12),
        skin: Color::srgb(0.92, 0.74, 0.60),
        accent_emissive: LinearRgba::new(0.8, 0.35, 0.08, 1.0),
        metallic: 0.18,
    },
    CostumeSpec {
        name: "Sehir Kosucusu",
        price: 150,
        jacket: Color::srgb(0.86, 0.22, 0.26),
        pants: Color::srgb(0.14, 0.16, 0.24),
        accent: Color::srgb(0.98, 0.84, 0.22),
        gear: Color::srgb(0.12, 0.14, 0.18),
        skin: Color::srgb(0.90, 0.72, 0.58),
        accent_emissive: LinearRgba::new(1.4, 1.1, 0.2, 1.0),
        metallic: 0.30,
    },
    CostumeSpec {
        name: "Neon Hayalet",
        price: 300,
        jacket: Color::srgb(0.12, 0.10, 0.26),
        pants: Color::srgb(0.08, 0.08, 0.16),
        accent: Color::srgb(0.12, 0.94, 1.0),
        gear: Color::srgb(0.96, 0.18, 0.74),
        skin: Color::srgb(0.88, 0.74, 0.66),
        accent_emissive: LinearRgba::new(0.25, 2.8, 3.4, 1.0),
        metallic: 0.55,
    },
    CostumeSpec {
        name: "Altin Imparator",
        price: 450,
        jacket: Color::srgb(0.96, 0.76, 0.18),
        pants: Color::srgb(0.22, 0.14, 0.08),
        accent: Color::srgb(1.0, 0.94, 0.56),
        gear: Color::srgb(0.82, 0.56, 0.12),
        skin: Color::srgb(0.92, 0.74, 0.60),
        accent_emissive: LinearRgba::new(2.6, 1.9, 0.35, 1.0),
        metallic: 0.82,
    },
    CostumeSpec {
        name: "Golge Ninja",
        price: 500,
        jacket: Color::srgb(0.08, 0.08, 0.12),
        pants: Color::srgb(0.05, 0.05, 0.08),
        accent: Color::srgb(0.66, 0.24, 1.0),
        gear: Color::srgb(0.18, 0.18, 0.24),
        skin: Color::srgb(0.88, 0.72, 0.60),
        accent_emissive: LinearRgba::new(1.8, 0.4, 3.2, 1.0),
        metallic: 0.45,
    },
    CostumeSpec {
        name: "Solar Valkyrie",
        price: 900,
        jacket: Color::srgb(0.98, 0.96, 0.92),
        pants: Color::srgb(0.28, 0.20, 0.14),
        accent: Color::srgb(1.0, 0.56, 0.14),
        gear: Color::srgb(0.98, 0.78, 0.22),
        skin: Color::srgb(0.92, 0.75, 0.62),
        accent_emissive: LinearRgba::new(3.2, 1.4, 0.25, 1.0),
        metallic: 0.76,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferedAction {
    LaneLeft,
    LaneRight,
    Jump,
    Slide,
}

#[derive(Debug, Clone)]
pub struct XorShift64(pub u64);

impl XorShift64 {
    pub fn new(seed: u64) -> Self {
        Self(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    pub fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn range_usize(&mut self, max_exclusive: usize) -> usize {
        if max_exclusive == 0 {
            0
        } else {
            (self.next_u64() as usize) % max_exclusive
        }
    }
}

#[derive(Resource)]
pub struct RunData {
    pub rng: XorShift64,
    pub time: f32,
    pub distance: f32,
    pub score: f32,
    pub best_score: u32,
    pub run_coins: u32,
    pub total_coins: u32,
    pub biome: Biome,
    pub rift_announced: bool,

    // Player kinematics
    pub lane: i8,
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub lean: f32,
    pub run_cycle: f32,
    pub slide_timer: f32,
    pub invuln_timer: f32,
    pub trauma: f32,

    // Input buffer (150ms, cleared on pause)
    pub buffered_action: Option<(BufferedAction, f32)>,

    // Power-ups & combo
    pub shield_active: bool,
    pub magnet_timer: f32,
    pub double_timer: f32,
    pub hoverboard_timer: f32,
    pub chronos_timer: f32,
    pub jetpack_timer: f32,
    pub dodge_streak: u32,
    pub combo_mult: f32,

    // Spawner timers
    pub next_spawn_dist: f32,
    pub sky_coin_timer: f32,
    pub sky_coin_lane: i8,

    // Callout toast
    pub callout_text: String,
    pub callout_color: Color,
    pub callout_timer: f32,

    // Costumes & garage
    pub unlocked_costumes: [bool; 6],
    pub selected_costume: usize,
    pub garage_preview: usize,
    pub costume_dirty: bool,
    pub muted: bool,
}

impl Default for RunData {
    fn default() -> Self {
        Self::new_seeded(20261217)
    }
}

impl RunData {
    pub fn new_seeded(seed: u64) -> Self {
        Self {
            rng: XorShift64::new(seed),
            time: 0.0,
            distance: 0.0,
            score: 0.0,
            best_score: 0,
            run_coins: 0,
            total_coins: 200,
            biome: Biome::Forest,
            rift_announced: false,
            lane: 0,
            x: 0.0,
            y: 0.0,
            vy: 0.0,
            lean: 0.0,
            run_cycle: 0.0,
            slide_timer: 0.0,
            invuln_timer: 0.0,
            trauma: 0.0,
            buffered_action: None,
            shield_active: false,
            magnet_timer: 0.0,
            double_timer: 0.0,
            hoverboard_timer: 0.0,
            chronos_timer: 0.0,
            jetpack_timer: 0.0,
            dodge_streak: 0,
            combo_mult: 1.0,
            next_spawn_dist: 26.0,
            sky_coin_timer: 0.0,
            sky_coin_lane: 0,
            callout_text: String::new(),
            callout_color: Color::WHITE,
            callout_timer: 0.0,
            unlocked_costumes: [true, false, false, false, false, false],
            selected_costume: 0,
            garage_preview: 0,
            costume_dirty: true,
            muted: false,
        }
    }

    pub fn reset_run(&mut self, seed: u64) {
        self.rng = XorShift64::new(seed);
        self.distance = 0.0;
        self.score = 0.0;
        self.run_coins = 0;
        self.biome = Biome::Forest;
        self.rift_announced = false;
        self.lane = 0;
        self.x = 0.0;
        self.y = 0.0;
        self.vy = 0.0;
        self.lean = 0.0;
        self.run_cycle = 0.0;
        self.slide_timer = 0.0;
        self.invuln_timer = 0.0;
        self.trauma = 0.0;
        self.buffered_action = None;
        self.shield_active = false;
        self.magnet_timer = 0.0;
        self.double_timer = 0.0;
        self.hoverboard_timer = 0.0;
        self.chronos_timer = 0.0;
        self.jetpack_timer = 0.0;
        self.dodge_streak = 0;
        self.combo_mult = 1.0;
        self.next_spawn_dist = 24.0;
        self.sky_coin_timer = 0.0;
        self.sky_coin_lane = 0;
        self.callout_timer = 0.0;
    }

    pub fn queue_action(&mut self, action: BufferedAction) {
        self.buffered_action = Some((action, INPUT_BUFFER_SECS));
    }

    pub fn clear_input_buffer(&mut self) {
        self.buffered_action = None;
    }

    pub fn set_callout(&mut self, msg: &str, color: Color, secs: f32) {
        self.callout_text.clear();
        self.callout_text.push_str(msg);
        self.callout_color = color;
        self.callout_timer = secs;
    }

    pub fn current_speed(&self) -> f32 {
        let base = (24.0 + self.distance * 0.011).min(42.0);
        let rift = if Biome::is_rift_approach(self.distance) {
            RIFT_SPEED_BOOST
        } else {
            1.0
        };
        let chronos = if self.chronos_timer > 0.0 {
            CHRONOS_SPEED_FACTOR
        } else {
            1.0
        };
        let jet = if self.jetpack_timer > 0.0 { 1.18 } else { 1.0 };
        base * rift * chronos * jet
    }

    pub fn target_fov_deg(&self) -> f32 {
        let mut fov = 60.0 + ((self.current_speed() - 24.0) * 0.22).clamp(0.0, 5.0);
        if Biome::is_rift_approach(self.distance) {
            fov += 4.5;
        }
        if self.jetpack_timer > 0.0 {
            fov += 5.5;
        }
        fov
    }

    pub fn activate_powerup(&mut self, kind: PowerUpKind) {
        match kind {
            PowerUpKind::Shield => {
                self.shield_active = true;
                self.set_callout("KALKAN AKTIF!", kind.color(), 1.5);
            }
            PowerUpKind::Magnet => {
                self.magnet_timer = MAGNET_DURATION;
                self.set_callout("MIKNATIS AKTIF!", kind.color(), 1.5);
            }
            PowerUpKind::DoubleScore => {
                self.double_timer = DOUBLE_SCORE_DURATION;
                self.set_callout("2X PUAN AKTIF!", kind.color(), 1.5);
            }
            PowerUpKind::Hoverboard => {
                self.hoverboard_timer = HOVERBOARD_DURATION;
                self.set_callout("HOVERBOARD HAZIR!", kind.color(), 1.5);
            }
            PowerUpKind::Chronos => {
                self.chronos_timer = CHRONOS_DURATION;
                self.set_callout("ZAMAN YAVASLADI!", kind.color(), 1.8);
            }
            PowerUpKind::Jetpack => {
                self.jetpack_timer = JETPACK_DURATION;
                self.slide_timer = 0.0;
                self.vy = 0.0;
                self.set_callout("JETPACK AKTIF • GOKYUZU KOSUSU!", kind.color(), 2.2);
            }
        }
    }

    pub fn register_perfect_dodge(&mut self, oncoming_bonus: bool) {
        self.dodge_streak += 1;
        let step = (self.dodge_streak / 5) as f32 * 0.25;
        self.combo_mult = (1.0 + step).min(3.0);
        let mult = if self.double_timer > 0.0 { 2.0 } else { 1.0 };
        let pts = if oncoming_bonus { 120.0 } else { 45.0 };
        self.score += pts * self.combo_mult * mult;
    }

    pub fn buy_or_equip_costume(&mut self, idx: usize) -> bool {
        if idx >= COSTUMES.len() {
            return false;
        }
        if self.unlocked_costumes[idx] {
            self.selected_costume = idx;
            self.costume_dirty = true;
            return true;
        }
        let price = COSTUMES[idx].price;
        if self.total_coins >= price {
            self.total_coins -= price;
            self.unlocked_costumes[idx] = true;
            self.selected_costume = idx;
            self.costume_dirty = true;
            return true;
        }
        false
    }

    /// Pure deterministic fixed-step tick for physics & timers (used by both Bevy FixedUpdate and headless unit tests).
    pub fn tick_kinematics(&mut self, dt: f32) {
        self.time += dt;
        let speed = self.current_speed();
        self.distance += speed * dt;
        let mult = if self.double_timer > 0.0 { 2.0 } else { 1.0 };
        self.score += speed * dt * 1.6 * self.combo_mult * mult;

        // Biome & Rift transitions
        let new_biome = Biome::from_distance(self.distance);
        if new_biome != self.biome {
            self.biome = new_biome;
            self.rift_announced = false;
            self.set_callout(
                match new_biome {
                    Biome::Forest => "BIYOM: ORMAN",
                    Biome::City => "BIYOM: SEHIR",
                    Biome::Cyberpunk => "BIYOM: SIBERPUNK",
                },
                Color::srgb(0.4, 0.95, 1.0),
                1.8,
            );
        } else if Biome::is_rift_approach(self.distance) && !self.rift_announced {
            self.rift_announced = true;
            self.set_callout(
                "PORTAL YAKLASIYOR • RIFT HIZI!",
                Color::srgb(1.0, 0.32, 0.86),
                2.0,
            );
        }

        // Consume input buffer
        if let Some((action, ttl)) = self.buffered_action {
            let next_ttl = ttl - dt;
            let consumed = match action {
                BufferedAction::LaneLeft => {
                    if self.lane > -1 {
                        self.lane -= 1;
                    }
                    true
                }
                BufferedAction::LaneRight => {
                    if self.lane < 1 {
                        self.lane += 1;
                    }
                    true
                }
                BufferedAction::Jump => {
                    if self.jetpack_timer <= 0.0 && self.y <= 0.05 {
                        self.vy = 13.8;
                        self.slide_timer = 0.0;
                        true
                    } else {
                        false
                    }
                }
                BufferedAction::Slide => {
                    if self.jetpack_timer <= 0.0 {
                        if self.y > 0.08 {
                            self.vy = -24.0;
                        }
                        self.slide_timer = 0.65;
                        true
                    } else {
                        false
                    }
                }
            };
            if consumed || next_ttl <= 0.0 {
                self.buffered_action = None;
            } else {
                self.buffered_action = Some((action, next_ttl));
            }
        }

        // Lateral interpolation & banking lean
        let target_x = lane_to_x(self.lane);
        let dx = target_x - self.x;
        self.x += dx * (1.0 - (-16.0 * dt).exp());
        self.lean = (-dx * 0.14).clamp(-0.42, 0.42);

        // Vertical physics / Jetpack flight
        let was_jetpack = self.jetpack_timer > 0.0;
        if was_jetpack {
            self.jetpack_timer = (self.jetpack_timer - dt).max(0.0);
            self.y += (JETPACK_ALTITUDE - self.y) * (1.0 - (-9.0 * dt).exp());
            self.vy = 0.0;
            if self.jetpack_timer <= 0.0 {
                self.invuln_timer = self.invuln_timer.max(JETPACK_LANDING_INVULN);
                self.set_callout("GUVENLI INIS!", PowerUpKind::Jetpack.color(), 1.2);
            }
        } else {
            self.vy -= 36.0 * dt;
            self.y += self.vy * dt;
            if self.y <= 0.0 {
                self.y = 0.0;
                self.vy = 0.0;
            }
        }

        // Timers
        self.slide_timer = (self.slide_timer - dt).max(0.0);
        self.invuln_timer = (self.invuln_timer - dt).max(0.0);
        self.magnet_timer = (self.magnet_timer - dt).max(0.0);
        self.double_timer = (self.double_timer - dt).max(0.0);
        self.hoverboard_timer = (self.hoverboard_timer - dt).max(0.0);
        self.chronos_timer = (self.chronos_timer - dt).max(0.0);
        self.callout_timer = (self.callout_timer - dt).max(0.0);
        self.trauma = (self.trauma - dt * 1.8).max(0.0);
        self.run_cycle += dt * speed * 0.55;
    }

    /// Resolves a collision with an obstacle. Returns `true` if the run ends (Game Over),
    /// or `false` if absorbed by Shield/Hoverboard/Invulnerability.
    pub fn resolve_hit(&mut self) -> bool {
        if self.invuln_timer > 0.0 || self.jetpack_timer > 0.0 {
            return false;
        }
        self.trauma = 0.9;
        self.dodge_streak = 0;
        self.combo_mult = 1.0;

        if self.hoverboard_timer > 0.0 {
            self.hoverboard_timer = 0.0;
            self.invuln_timer = 1.6;
            self.set_callout("KAYKAY KURTARDI!", PowerUpKind::Hoverboard.color(), 1.4);
            return false;
        }
        if self.shield_active {
            self.shield_active = false;
            self.invuln_timer = 1.5;
            self.set_callout("KALKAN KIRILDI!", PowerUpKind::Shield.color(), 1.4);
            return false;
        }
        self.best_score = self.best_score.max(self.score as u32);
        self.total_coins += self.run_coins;
        true
    }
}
