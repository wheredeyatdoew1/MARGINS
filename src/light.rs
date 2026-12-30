//! What light there is over the field: a bright day, a low sun, or night under floodlights. All of it is the engine's own
//! light and shadow; the drawn look with its two flat tones is still in every material (`cel`), and `round` leaves it out.

use glam::Vec3;
use russet_core::look::{DayDef, FogDef, GradeDef, LightDef, Look, LookDef, ShadowDef, SkyDef, SunDef};
use russet_ecs::World;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Hour {
    #[default]
    Day,
    Dusk,
    Night,
}

impl Hour {
    pub const ALL: [Hour; 3] = [Hour::Day, Hour::Dusk, Hour::Night];

    pub fn name(self) -> &'static str {
        ["DAY", "DUSK", "NIGHT"][self as usize]
    }

    /// When a game with this number is played: most in the evening, as on television. (MARGINS_HOUR: always then.)
    pub fn of(game: u32) -> Hour {
        if let Some(h) = std::env::var("MARGINS_HOUR").ok().and_then(|h| Hour::ALL.into_iter().find(|x| x.name().eq_ignore_ascii_case(&h))) {
            return h;
        }
        match (game.wrapping_mul(0x9e37_79b1) >> 16) % 10 {
            0..=3 => Hour::Day,
            4..=5 => Hour::Dusk,
            _ => Hour::Night,
        }
    }

    /// When this game of a league is on: as the rules have it, or as it falls.
    pub fn by(time: u8, game: u32) -> Hour {
        (time as usize).checked_sub(1).and_then(|k| Hour::ALL.get(k).copied()).unwrap_or_else(|| Hour::of(game))
    }

    pub fn look(self) -> LookDef {
        let shadows = ShadowDef { ao: 0.75, ao_radius: 0.0, distance: 95.0, softness: 2.2, tall: 110.0, grass: false, ..Default::default() };
        let clouds = SkyDef { cloud_base: 420.0, cloud_top: 900.0, ..Default::default() };
        match self {
            Hour::Day => LookDef {
                round: true,
                sun: SunDef { color: Vec3::new(1.0, 0.93, 0.80), intensity: 3.1, ..Default::default() },
                sky: SkyDef { zenith: Vec3::new(0.045, 0.19, 0.62), horizon: Vec3::new(0.34, 0.56, 0.88), ground: Vec3::new(0.10, 0.17, 0.07), ambient: 0.46, clouds: 0.56, cloud_density: 0.045, ..clouds },
                fog: FogDef { density: 0.0007, color: Vec3::new(0.42, 0.58, 0.86), shafts: 0.35, ..Default::default() },
                shadows,
                grade: GradeDef { exposure: -0.78, contrast: 1.25, saturation: 1.14, vibrance: 0.22, bloom: 0.05, vignette: 0.30, ..Default::default() },
                day: Some(DayDef { hour: 10.0, azimuth: 92.0, noon: 52.0, ..Default::default() }),
                ..Default::default()
            },
            Hour::Dusk => LookDef {
                round: true,
                sun: SunDef { color: Vec3::new(1.0, 0.56, 0.26), intensity: 3.4, ..Default::default() },
                sky: SkyDef { zenith: Vec3::new(0.10, 0.17, 0.52), horizon: Vec3::new(0.70, 0.40, 0.40), ground: Vec3::new(0.12, 0.12, 0.10), ambient: 1.7, clouds: 0.52, cloud_density: 0.040, ..clouds },
                fog: FogDef { density: 0.0006, color: Vec3::new(0.50, 0.40, 0.50), shafts: 0.5, ..Default::default() },
                shadows,
                grade: GradeDef { exposure: -0.45, contrast: 1.22, saturation: 1.14, vibrance: 0.25, bloom: 0.07, vignette: 0.32, ..Default::default() },
                day: Some(DayDef { hour: 15.5, azimuth: 24.0, noon: 52.0, ..Default::default() }),
                lights: lamps(26.0),
                ..Default::default()
            },
            Hour::Night => LookDef {
                round: true,
                sky: SkyDef { ground: Vec3::new(1.3, 1.6, 1.0), ambient: 5.2, clouds: 0.46, cloud_density: 0.030, key: 0.05, ..clouds },
                fog: FogDef { density: 0.0006, color: Vec3::new(0.7, 1.0, 1.9), shafts: 0.30, ..Default::default() },
                shadows,
                grade: GradeDef { exposure: -1.25, contrast: 1.34, saturation: 1.05, vibrance: 0.30, bloom: 0.10, vignette: 0.55, temperature: -0.10, ..Default::default() },
                // (The moon is the floodlights: high up, and white.)
                day: Some(DayDef { hour: 0.0, azimuth: 49.0, noon: 52.0, moon: Vec3::new(2.25, 2.45, 2.70), night_exposure: 0.0, ..Default::default() }),
                lights: lamps(36.0),
                ..Default::default()
            },
        }
    }
}

/// Lamps under the roof: they reach the stands, which the floodlights leave in the dark.
fn lamps(power: f32) -> Vec<LightDef> {
    [(-52.0f32, 46.0f32), (-18.0, 46.0), (18.0, 46.0), (52.0, 46.0), (76.0, 0.0)].into_iter().flat_map(|(x, z)| [(x, z), (-x, -z)]).map(|(x, z)| LightDef { at: Vec3::new(x, 23.5, z), color: Vec3::new(1.0, 0.93, 0.84), intensity: power, range: 34.0, dusk: false }).collect()
}

/// Puts the light of this hour over a match.
pub fn falls(w: &mut World, hour: Hour) {
    let mut look = hour.look();
    if let Ok(t) = std::env::var("MARGINS_LOOK").map(|p| std::fs::read_to_string(p).unwrap_or_default()) {
        look = russet_core::scene::Scene::from_ron(&format!("(name: \"x\", look: Some({t}))")).ok().and_then(|s| s.look).unwrap_or(look);
    }
    w.insert_resource(Look(look));
}
