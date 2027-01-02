//! What light there is over the field: a bright day, a low sun, or night under floodlights. All of it is the engine's own
//! light and shadow; the drawn look with its two flat tones is still in every material (`cel`), and `round` leaves it out.

use glam::Vec3;
use russet_core::look::{DayDef, FogDef, GradeDef, LightDef, Look, LookDef, ShadowDef, SkyDef, SunDef};
use russet_ecs::World;
use margins::league::League;
use margins::play::Play;

/// What time it is over the field (hours after midnight; a game that goes on past it has more than 24).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Clock(pub f32);

/// How long a whole game takes, pauses and halftime included (hours).
const LASTS: f32 = 3.1;
/// Clocks are an hour ahead of the sun.
const AHEAD: f32 = 1.0;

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

    /// When a game with this number is played: most in the evening, as on television.
    pub fn of(game: u32) -> Hour {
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

    /// When such a game kicks off.
    pub fn begins(self) -> f32 {
        [13.0, 16.4, 20.25][self as usize]
    }

    /// Which of them it is at this time.
    pub fn at(clock: f32) -> Hour {
        let u = parts(clock);
        Hour::ALL[if u[2] >= 0.5 { 2 } else if u[1] >= 0.5 { 1 } else { 0 }]
    }

    fn look(self) -> LookDef {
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
                
                lights: lamps(26.0),
                ..Default::default()
            },
            Hour::Night => LookDef {
                round: true,
                sky: SkyDef { ground: Vec3::new(0.078, 0.096, 0.060), ambient: 2.8, clouds: 0.46, cloud_density: 0.030, key: 0.05, ..clouds },
                fog: FogDef { density: 0.0006, color: Vec3::new(0.7, 1.0, 1.9), shafts: 0.30, ..Default::default() },
                // (Four towers fill in what one of them leaves dark.)
                shadows: ShadowDef { strength: 0.58, ao: 0.52, softness: 3.0, ..shadows },
                grade: GradeDef { exposure: -1.36, contrast: 1.07, lift: DEEP * Vec3::new(0.72, 0.78, 1.0), saturation: 1.18, vibrance: 0.30, bloom: 0.16, glare: 0.6, vignette: 0.42, temperature: -0.10, ..Default::default() },
                lights: lamps(36.0),
                ..Default::default()
            },
        }
    }
}

/// How much of a day, of a low sun and of a night there is in this hour: one goes over into the next.
pub fn parts(clock: f32) -> [f32; 3] {
    let smooth = |a: f32, b: f32| { let t = ((clock - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
    let (low, night) = (smooth(14.4, 16.4), smooth(17.3, 19.2));
    [1.0 - low, low * (1.0 - night), low * night]
}

/// The light at this time: the sun goes down over one end of the field, then the floodlights come on and the moon rises
/// over the other.
pub fn look_at(clock: f32) -> LookDef {
    use crate::settings::{Is, of_at, on};
    let u = parts(clock);
    let all: [LookDef; 3] = std::array::from_fn(|h| {
        let mut look = Hour::ALL[h].look();
        // What whoever plays wants of it.
        let part = |is: Is| of_at(is, h) as f32 * 0.01;
        (look.fog.density, look.fog.shafts) = (look.fog.density * part(Is::Fog), look.fog.shafts * part(Is::Fog).min(1.0));
        (look.grade.bloom, look.grade.glare) = (look.grade.bloom * part(Is::Bloom), look.grade.glare * part(Is::Glare));
        look.grade.exposure += 0.12 * of_at(Is::Bright, h) as f32;
        look.grade.contrast *= 1.0 + 0.03 * of_at(Is::Contrast, h) as f32;
        // (Down to no color at all, whatever is added to the pale ones.)
        (look.grade.saturation, look.grade.vibrance) = (look.grade.saturation * part(Is::Color), look.grade.vibrance * part(Is::Color));
        look.grade.vignette = (look.grade.vignette * part(Is::Edges)).min(0.9);
        look
    });
    let n = |f: &dyn Fn(&LookDef) -> f32| all.iter().zip(u).map(|(l, u)| f(l) * u).sum::<f32>();
    let v = |f: &dyn Fn(&LookDef) -> Vec3| all.iter().zip(u).map(|(l, u)| f(l) * u).sum::<Vec3>();
    let mut look = all[0].clone();
    // (The floodlights: high up, and white.)
    look.day = Some(DayDef { hour: clock - AHEAD, azimuth: 24.0, noon: 52.0, moon: Vec3::new(2.25, 2.45, 2.70), night_exposure: 0.0, flood: FLOOD, ..Default::default() });
    // (What the engine takes of the sky's light as it gets dark is in what each of them says already.)
    let light = LookDef { sky: SkyDef { ground: Vec3::ONE, ambient: 1.0, ..look.sky }, ..look.clone() }.moment(0.0);
    look.sun = SunDef { color: v(&|l| l.sun.color), intensity: n(&|l| l.sun.intensity), ..look.sun };
    look.sky = SkyDef {
        zenith: v(&|l| l.sky.zenith),
        horizon: v(&|l| l.sky.horizon),
        ground: v(&|l| l.sky.ground) / light.ground.x,
        ambient: n(&|l| l.sky.ambient) / light.ambient,
        clouds: n(&|l| l.sky.clouds) * on(Is::Clouds) as u8 as f32,
        cloud_density: n(&|l| l.sky.cloud_density),
        key: n(&|l| l.sky.key),
        ..look.sky
    };
    look.fog = FogDef { density: n(&|l| l.fog.density), color: v(&|l| l.fog.color), shafts: n(&|l| l.fog.shafts), ..look.fog };
    look.shadows = ShadowDef { strength: n(&|l| l.shadows.strength) * on(Is::Shadows) as u8 as f32, ao: n(&|l| l.shadows.ao) * on(Is::Corners) as u8 as f32, softness: n(&|l| l.shadows.softness), ..look.shadows };
    look.grade = GradeDef {
        exposure: n(&|l| l.grade.exposure),
        contrast: n(&|l| l.grade.contrast),
        lift: v(&|l| l.grade.lift),
        saturation: n(&|l| l.grade.saturation),
        vibrance: n(&|l| l.grade.vibrance),
        bloom: n(&|l| l.grade.bloom),
        glare: n(&|l| l.grade.glare),
        vignette: n(&|l| l.grade.vignette),
        temperature: n(&|l| l.grade.temperature),
        ..look.grade
    };
    let power = 26.0 * u[1] + 36.0 * u[2];
    look.lights = if power > 0.5 { lamps(power) } else { Vec::new() };
    look
}

/// Toward the floodlights, for whoever goes the first way.
const FLOOD: Vec3 = Vec3::new(-0.465, 1.038, 0.404);

/// Lamps under the roof: they reach the stands, which the floodlights leave in the dark.
fn lamps(power: f32) -> Vec<LightDef> {
    [(-52.0f32, 46.0f32), (-18.0, 46.0), (18.0, 46.0), (52.0, 46.0), (76.0, 0.0)].into_iter().flat_map(|(x, z)| [(x, z), (-x, -z)]).map(|(x, z)| LightDef { at: Vec3::new(x, 23.5, z), color: Vec3::new(1.0, 0.93, 0.84), intensity: power, range: 34.0, dusk: false }).collect()
}

/// Puts the light of this time over a match. (MARGINS_HOUR: always that of this time of day, or of this clock.)
pub fn falls(w: &mut World, clock: f32) {
    let clock = fixed().unwrap_or(clock);
    let hour = Hour::at(clock);
    crate::settings::at_hour(hour as usize);
    let mut look = look_at(clock);
    if let Ok(t) = std::env::var("MARGINS_LOOK").map(|p| std::fs::read_to_string(p).unwrap_or_default()) {
        look = russet_core::scene::Scene::from_ron(&format!("(name: \"x\", look: Some({t}))")).ok().and_then(|s| s.look).unwrap_or(look);
    }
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
    w.insert_resource(Clock(clock));
}

fn fixed() -> Option<f32> {
    let h = std::env::var("MARGINS_HOUR").ok()?;
    h.parse().ok().or_else(|| Hour::ALL.into_iter().find(|x| x.name().eq_ignore_ascii_case(&h)).map(Hour::begins))
}

/// When this game of a league kicks off (hours): as its rules have it, by the league's own clock if that runs, or as it falls.
pub fn kickoff(l: &League, game: u32) -> f32 {
    if l.rule.time == 0 && l.is_live() { (l.kicks_at(game) / 3600.0) as f32 } else { Hour::by(l.rule.time, game).begins() }
}

/// What time it is in a game that kicked off then, by how much of it has been played.
pub fn during(kickoff: f32, p: &Play) -> f32 {
    let of = |long: f32| (1.0 - p.clock / long.max(1.0)).clamp(0.0, 1.0);
    let done = match p.quarter { 0 => 0.0, q @ 1..=4 => (q as f32 - 1.0 + of(p.long)) * 0.235 + if q > 2 { 0.06 } else { 0.0 }, _ => 1.0 + 0.1 * of(p.long) };
    kickoff + LASTS * done
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The light never jumps from one minute to the next, and it goes from a high sun over a low one to floodlights.
    #[test]
    fn the_light_goes_on_evenly() {
        let of = |clock: f32| { let l = look_at(clock); let m = l.moment(0.0); (l, m) };
        let mut was = of(12.0);
        for k in 1..=12 * 60 {
            let now = of(12.0 + k as f32 / 60.0);
            let d = |a: Vec3, b: Vec3| (a - b).abs().max_element();
            assert!(d(now.1.key, was.1.key) < 0.16 && d(now.1.zenith, was.1.zenith) < 0.03 && d(now.1.horizon, was.1.horizon) < 0.04, "minute {k}: {:?} {:?}", now.1, was.1);
            assert!((now.1.ambient - was.1.ambient).abs() < 0.12 && (now.0.grade.exposure - was.0.grade.exposure).abs() < 0.02, "minute {k}");
            // (Where it comes from changes only while there is next to nothing of it.)
            assert!(now.1.key_dir.dot(was.1.key_dir) > 0.999 || now.1.key.max_element() < 0.02, "minute {k}: {:?}", now.1.key);
            was = now;
        }
        let y = |clock: f32| of(clock).1.sun_dir.y;
        assert!(y(13.0) > 0.7 && y(16.4) > 0.3 && y(16.4) < 0.6 && y(20.0) < -0.1);
        assert!(of(23.0).1.moon_dir.y > of(20.0).1.moon_dir.y + 0.2, "the moon rises");
        assert_eq!([13.0, 16.4, 20.25, 25.0].map(Hour::at), [Hour::Day, Hour::Dusk, Hour::Night, Hour::Night]);
    }
}
