//! What light there is over the field: a bright day, a low sun, or night under floodlights. All of it is the engine's own
//! light and shadow; the drawn look with its two flat tones is still in every material (`cel`), and `round` leaves it out.

use glam::Vec3;
use russet_core::look::{DayDef, FogDef, GradeDef, LightDef, Look, LookDef, ShadowDef, SkyDef, SunDef};
use russet_ecs::World;

/// What is left where no light falls: a deep blue grey, a good step above black. (A tenth of it is added to what
/// shows, and of so little the film's curve leaves a quarter.)
const DEEP: Vec3 = Vec3::new(0.30, 0.34, 0.45);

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
        // (Never all the way dark: what lies in them still gets some of the light that throws them.)
        let shadows = ShadowDef { strength: 0.80, ao: 0.62, ao_radius: 0.0, distance: 95.0, softness: 2.2, tall: 110.0, grass: false, ..Default::default() };
        let clouds = SkyDef { cloud_base: 420.0, cloud_top: 900.0, cloud_shade: 0.30, ..Default::default() };
        match self {
            Hour::Day => LookDef {
                round: true,
                sun: SunDef { color: Vec3::new(1.0, 0.93, 0.80), intensity: 3.1, ..Default::default() },
                sky: SkyDef { zenith: Vec3::new(0.045, 0.19, 0.62), horizon: Vec3::new(0.34, 0.56, 0.88), ground: Vec3::new(0.11, 0.15, 0.13), ambient: 0.58, clouds: 0.56, cloud_density: 0.045, ..clouds },
                fog: FogDef { density: 0.0013, color: Vec3::new(0.40, 0.57, 0.88), shafts: 0.35, ..Default::default() },
                shadows,
                grade: GradeDef { exposure: -0.90, contrast: 1.04, lift: DEEP * 0.9, saturation: 1.23, vibrance: 0.22, bloom: 0.10, glare: 0.35, vignette: 0.24, ..Default::default() },
                day: Some(DayDef { hour: 10.0, azimuth: 92.0, noon: 52.0, ..Default::default() }),
                ..Default::default()
            },
            Hour::Dusk => LookDef {
                round: true,
                sun: SunDef { color: Vec3::new(1.0, 0.56, 0.26), intensity: 3.4, ..Default::default() },
                sky: SkyDef { zenith: Vec3::new(0.10, 0.17, 0.52), horizon: Vec3::new(0.70, 0.40, 0.40), ground: Vec3::new(0.12, 0.12, 0.10), ambient: 1.7, clouds: 0.52, cloud_density: 0.040, ..clouds },
                fog: FogDef { density: 0.0006, color: Vec3::new(0.50, 0.40, 0.50), shafts: 0.5, ..Default::default() },
                // (So low, the edge of the roof's shadow is a wide one.)
                shadows: ShadowDef { strength: 0.74, softness: 5.0, ..shadows },
                grade: GradeDef { exposure: -0.56, contrast: 1.04, lift: DEEP, saturation: 1.23, vibrance: 0.25, bloom: 0.13, glare: 0.5, vignette: 0.28, ..Default::default() },
                day: Some(DayDef { hour: 15.5, azimuth: 24.0, noon: 52.0, ..Default::default() }),
                lights: lamps(26.0),
                ..Default::default()
            },
            Hour::Night => LookDef {
                round: true,
                sky: SkyDef { ground: Vec3::new(1.3, 1.6, 1.0), ambient: 8.0, clouds: 0.46, cloud_density: 0.030, key: 0.05, ..clouds },
                fog: FogDef { density: 0.0006, color: Vec3::new(0.7, 1.0, 1.9), shafts: 0.30, ..Default::default() },
                // (Four towers fill in what one of them leaves dark.)
                shadows: ShadowDef { strength: 0.58, ao: 0.52, softness: 3.0, ..shadows },
                grade: GradeDef { exposure: -1.36, contrast: 1.07, lift: DEEP * Vec3::new(0.72, 0.78, 1.0), saturation: 1.18, vibrance: 0.30, bloom: 0.16, glare: 0.6, vignette: 0.42, temperature: -0.10, ..Default::default() },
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
    // What whoever plays wants of it.
    use crate::settings::{Is, of, on, part};
    crate::settings::at_hour(hour as usize);
    (look.shadows.strength, look.shadows.ao) = (look.shadows.strength * on(Is::Shadows) as u8 as f32, look.shadows.ao * on(Is::Corners) as u8 as f32);
    look.sky.clouds *= on(Is::Clouds) as u8 as f32;
    (look.fog.density, look.fog.shafts) = (look.fog.density * part(Is::Fog), look.fog.shafts * part(Is::Fog).min(1.0));
    (look.grade.bloom, look.grade.glare) = (look.grade.bloom * part(Is::Bloom), look.grade.glare * part(Is::Glare));
    look.grade.exposure += 0.12 * of(Is::Bright) as f32;
    look.grade.contrast *= 1.0 + 0.03 * of(Is::Contrast) as f32;
    // (Down to no color at all, whatever is added to the pale ones.)
    (look.grade.saturation, look.grade.vibrance) = (look.grade.saturation * part(Is::Color), look.grade.vibrance * part(Is::Color));
    look.grade.vignette = (look.grade.vignette * part(Is::Edges)).min(0.9);
    // (MARGINS_LESS: without some of it, to see what each costs.)
    let less = std::env::var("MARGINS_LESS").unwrap_or_default();
    for l in less.split(',') {
        match l {
            "corners" => look.shadows.ao = 0.0,
            "glare" => look.grade.glare = 0.0,
            "bloom" => look.grade.bloom = 0.0,
            "fog" => look.fog.density = 0.0,
            "clouds" => look.sky.clouds = 0.0,
            "lamps" => look.lights.clear(),
            "crowd" => { w.try_resource_mut::<russet_core::throng::Throng>().into_iter().for_each(|t| t.all.clear()); }
            "grass" => { w.try_resource_mut::<russet_core::fx::Fx>().into_iter().for_each(|f| f.grass = Default::default()); }
            _ => {}
        }
    }
    w.insert_resource(Look(look));
    w.insert_resource(hour);
}
