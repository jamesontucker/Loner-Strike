//! Weapon Studio's visualizer as data (for MCP; the studio draws the same in WeaponCharts.tsx and
//! projPath.ts): where shots land, the timeline of shots and reloads, damage and shots to kill
//! by distance and hit area, and a projectile's path with its bounces and splits.

use super::weapons::{pick_base, Weapon};
use serde_json::{json, Value};

const M: f32 = 0.0254; // meters a unit

/// Hit-area multipliers as gm_customweapons hit_mult uses them.
fn hit_mult(w: &Weapon, area: &str) -> f32 {
    match area {
        "head" => w.headshot,
        "stomach" => 1.25,
        "leg" => 0.75,
        _ => 1.0,
    }
}

/// Where n shots land at a distance, as yaw/pitch degrees (standing still): the pattern's
/// points, or an even spread over the cone (a fixed sequence, so the answer is the same each time).
pub fn spread_points(w: &Weapon, shots: usize) -> Vec<[f32; 2]> {
    let pellets = w.pellets_fired() as usize;
    if w.spread == "pattern" {
        return w.pattern_points().iter().map(|(y, p)| [*y, *p]).collect();
    }
    if w.spread == "laser" || w.spread_deg <= 0.0 {
        return vec![[0.0, 0.0]];
    }
    let n = (shots * pellets).clamp(1, 400);
    // (a golden-angle spiral: even over the cone's area, like the plugin's random sqrt(r))
    (0..n)
        .map(|i| {
            let r = w.spread_deg * ((i as f32 + 0.5) / n as f32).sqrt();
            let a = i as f32 * 2.399_963;
            [r * a.cos(), r * a.sin()]
        })
        .collect()
}

/// Shots, bursts, reloads and draw over `secs` seconds with the trigger held.
pub fn timeline(w: &Weapon, secs: f32) -> Value {
    let mut shots = Vec::new();
    let mut spans = Vec::new();
    let draw = 1.0_f32;
    spans.push(json!({"from": 0.0, "to": draw, "kind": "draw"}));
    let mut t = draw;
    let mut clip = w.clip as i32;
    let ammo_use = w.more.get("ammo_use").and_then(|v| v.parse::<i32>().ok()).unwrap_or(1).max(0);
    let mut in_burst = 0;
    while t < secs && shots.len() < 2000 {
        if clip <= 0 && ammo_use > 0 {
            let r = if w.class == "shotgun" { w.reload / 2.0 * w.clip } else { w.reload };
            spans.push(json!({"from": t, "to": t + r, "kind": "reload"}));
            t += r;
            clip = w.clip as i32;
            continue;
        }
        shots.push((t * 1000.0).round() / 1000.0);
        clip -= ammo_use;
        t += if w.fire_mode == "burst" {
            in_burst += 1;
            if in_burst >= w.burst as i32 {
                in_burst = 0;
                (w.rate * 3.0).max(0.25)
            } else {
                w.rate
            }
        } else {
            w.rate
        };
    }
    json!({"secs": secs, "shots": shots, "spans": spans, "shotsInSecs": shots.len()})
}

/// Damage of one hit at a distance (units), by hit area, and the shots (with every pellet
/// hitting) to take 100 health with no armor.
pub fn damage_table(w: &Weapon) -> Value {
    let pellets = w.pellets_fired() as f32;
    let rows: Vec<Value> = [200.0_f32, 600.0, 1200.0, 2000.0, 3000.0]
        .iter()
        .map(|d| {
            let base = w.damage * w.range_mod.powf(d / 500.0);
            let areas: serde_json::Map<String, Value> = ["head", "chest", "stomach", "leg"]
                .iter()
                .map(|a| {
                    let hit = base * hit_mult(w, a) * pellets;
                    let kill = if hit > 0.0 { (100.0 / hit).ceil() } else { f32::INFINITY };
                    (a.to_string(), json!({"damage": (hit * 10.0).round() / 10.0, "shotsToKill": if kill.is_finite() { json!(kill) } else { Value::Null }}))
                })
                .collect();
            json!({"units": d, "meters": (d * M).round(), "areas": areas})
        })
        .collect();
    json!({"pellets": pellets, "rows": rows, "dps": (w.damage * pellets / w.rate.max(0.03) * 10.0).round() / 10.0})
}

fn num(w: &Weapon, k: &str, d: f32) -> f32 {
    w.more.get(k).and_then(|v| v.parse::<f32>().ok()).filter(|x| x.is_finite()).unwrap_or(d)
}

/// A projectile's path in a side view (projPath.ts's math): fired at `pitch` degrees from eye
/// height, a floor and a wall `wall` units ahead; split children from `all`, 3 levels deep.
pub fn proj_path(w: &Weapon, all: &[Weapon], pitch: f32, wall: f32) -> Value {
    struct Out {
        lines: Vec<Value>,
        events: Vec<Value>,
        budget: i32,
    }
    fn fly(p: &Weapon, all: &[Weapon], x0: f32, y0: f32, vx0: f32, vy0: f32, depth: u32, wall: f32, out: &mut Out) {
        if out.budget <= 0 {
            return;
        }
        out.budget -= 1;
        const DT: f32 = 0.02;
        let (mut x, mut y, mut vx, mut vy) = (x0, y0, vx0, vy0);
        let grav = p.proj_gravity * 800.0;
        let (drag, accel) = (num(p, "proj_drag", 0.0), num(p, "proj_accel", 0.0));
        let (bounces, elastic, friction) = (num(p, "proj_bounces", 0.0) as i32, num(p, "proj_elastic", 0.6), num(p, "proj_friction", 0.2));
        let sticky = p.more.get("proj_sticky").map(String::as_str).unwrap_or("none");
        let (life, fuse) = (num(p, "proj_life", 8.0).min(30.0), num(p, "proj_fuse", 0.0));
        let waits = p.more.get("proj_remote").is_some_and(|v| v == "1") || num(p, "proj_mine", 0.0) > 0.0;
        let split = p.more.get("proj_split").and_then(|c| all.iter().find(|x| &x.name == c && x.name != p.name));
        let split_on = p.more.get("proj_split_on").map(String::as_str).unwrap_or("impact");
        let split_time = num(p, "proj_split_time", 1.0);
        let mut points = vec![[x, y]];
        let mut bounced = 0;
        let mut split_at: Option<(f32, f32, f32, f32)> = None;
        let ev = |k: &str, x: f32, y: f32, out: &mut Out| out.events.push(json!({"kind": k, "x": x.round(), "y": y.round(), "depth": depth}));
        let mut t = 0.0;
        loop {
            if t >= life {
                ev("expire", x, y, out);
                if split_on == "expire" {
                    split_at = Some((x, y, 0.0, 1.0));
                }
                break;
            }
            if fuse > 0.0 && t >= fuse {
                ev("impact", x, y, out);
                split_at = Some((x, y, 0.0, 1.0));
                break;
            }
            if split_on == "timer" && split.is_some() && t >= split_time {
                split_at = Some((x, y, if vx >= 0.0 { 1.0 } else { -1.0 }, 0.0));
                break;
            }
            vy -= grav * DT;
            if drag > 0.0 {
                let k = (1.0 - drag * DT).max(0.0);
                vx *= k;
                vy *= k;
            }
            if accel != 0.0 {
                let sp = (vx * vx + vy * vy).sqrt();
                if sp > 1.0 {
                    let ns = (sp + accel * DT).clamp(0.0, 6000.0);
                    vx = vx / sp * ns;
                    vy = vy / sp * ns;
                }
            }
            let (nx, ny) = (x + vx * DT, y + vy * DT);
            let hit = if ny <= 0.0 {
                Some((x + vx * DT * (y / (y - ny).max(1e-6)), 0.0, 0.0, 1.0))
            } else if nx >= wall {
                Some((wall, y + vy * DT * ((wall - x) / (nx - x).max(1e-6)), -1.0, 0.0))
            } else {
                None
            };
            if let Some((hx, hy, nnx, nny)) = hit {
                let sp = (vx * vx + vy * vy).sqrt();
                if bounced < bounces && sp > 40.0 {
                    bounced += 1;
                    let dn = vx * nnx + vy * nny;
                    let (vnx, vny) = (dn * nnx, dn * nny);
                    vx = (vx - vnx) * (1.0 - friction) - vnx * elastic;
                    vy = (vy - vny) * (1.0 - friction) - vny * elastic;
                    x = hx + nnx * 2.0;
                    y = hy + nny * 2.0;
                    points.push([x, y]);
                    ev("bounce", x, y, out);
                    if split_on == "bounce" && split_at.is_none() {
                        split_at = Some((x, y, nnx, nny));
                        break;
                    }
                    t += DT;
                    continue;
                }
                points.push([hx, hy]);
                if sticky == "world" || sticky == "both" || waits || (bounces > 0 && fuse > 0.0) {
                    ev("stick", hx, hy, out);
                    // (it waits there: the fuse sets it off)
                    if fuse > 0.0 {
                        ev("impact", hx, hy, out);
                        split_at = Some((hx, hy, nnx, nny));
                    }
                    break;
                }
                ev("impact", hx, hy, out);
                if split_on == "impact" || split_on == "expire" {
                    split_at = Some((hx, hy, nnx, nny));
                }
                break;
            }
            x = nx;
            y = ny;
            points.push([x, y]);
            t += DT;
        }
        // (fewer points: every 3rd, the ends kept)
        let n = points.len();
        let thin: Vec<[f32; 2]> = points.iter().enumerate().filter(|(i, _)| i % 3 == 0 || *i + 1 == n).map(|(_, p)| [p[0].round(), p[1].round()]).collect();
        out.lines.push(json!({"weapon": p.name, "depth": depth, "points": thin}));
        if let (Some(c), Some((sx, sy, nx, ny))) = (split, split_at) {
            if depth < 3 {
                out.events.push(json!({"kind": "split", "x": sx.round(), "y": sy.round(), "depth": depth}));
                let count = num(p, "proj_split_count", 4.0).clamp(1.0, 8.0) as usize;
                let spread = num(p, "proj_split_spread", 30.0).to_radians();
                let base = ny.atan2(nx);
                for k in 0..count {
                    let a = base + ((k as f32 + 0.5) / count as f32 - 0.5) * spread;
                    let s = c.proj_speed.max(100.0);
                    fly(c, all, sx + nx * 4.0, sy + ny * 4.0, a.cos() * s, a.sin() * s, depth + 1, wall, out);
                }
            }
        }
    }
    let mut out = Out { lines: Vec::new(), events: Vec::new(), budget: 64 };
    let s = w.proj_speed.max(100.0);
    let a = pitch.to_radians();
    fly(w, all, 0.0, 64.0, a.cos() * s, a.sin() * s, 0, wall, &mut out);
    let count = |k: &str| out.events.iter().filter(|e| e["kind"] == k).count();
    let not_drawn: Vec<&str> = ["proj_homing", "proj_return", "proj_orbit"].into_iter().filter(|k| w.more.contains_key(*k)).collect();
    json!({
        "view": "side view: x forward, y up (units); a floor at y 0 and a wall at x = wall",
        "pitch": pitch, "wall": wall,
        "bounces": count("bounce"), "splits": count("split"), "projectiles": out.lines.len(),
        "lines": out.lines, "events": out.events,
        "notDrawn": not_drawn,
    })
}

/// Everything at once (MCP weapon_visualize).
pub fn all(w: &Weapon, list: &[Weapon], pitch: f32, wall: f32) -> Value {
    let (b, auto) = pick_base(w);
    let mut v = json!({
        "weapon": w.name,
        "base": {"name": b.name, "picked": auto, "rate": b.rate},
        "spread": {"points": spread_points(w, 30), "units": "degrees (yaw, pitch) off the aim, standing still"},
        "timeline": timeline(w, 6.0),
        "damage": damage_table(w),
    });
    if w.projectile != "none" {
        v["path"] = proj_path(w, list, pitch, wall);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::weapons::defaults;

    #[test]
    fn numbers_for_agents() {
        let mut w = defaults("x");
        w.damage = 50.0;
        w.range_mod = 1.0;
        let t = damage_table(&w);
        assert_eq!(t["rows"][0]["areas"]["head"]["damage"], json!(200.0));
        assert_eq!(t["rows"][0]["areas"]["chest"]["shotsToKill"], json!(2.0));
        w.clip = 3.0;
        w.rate = 0.5;
        w.reload = 1.0;
        let tl = timeline(&w, 4.0);
        assert_eq!(tl["shots"], json!([1.0, 1.5, 2.0, 3.5]));
        assert_eq!(spread_points(&w, 10).len(), 10);
        w.spread = "laser".into();
        assert_eq!(spread_points(&w, 10).len(), 1);
    }

    #[test]
    fn a_path_with_bounces_and_splits() {
        let mut g = defaults("cluster");
        g.projectile = "grenade".into();
        g.proj_speed = 800.0;
        g.proj_gravity = 1.0;
        g.set("proj_bounces", "2");
        g.set("proj_fuse", "1.5");
        g.set("proj_split", "bomb");
        g.set("proj_split_count", "5");
        let mut b = defaults("bomb");
        b.projectile = "grenade".into();
        b.proj_speed = 350.0;
        b.proj_gravity = 1.0;
        b.set("proj_fuse", "0.8");
        let p = proj_path(&g, &[g.clone(), b], 10.0, 1500.0);
        assert!(p["bounces"].as_u64().unwrap() >= 1, "{p}");
        assert_eq!(p["splits"], json!(1));
        assert_eq!(p["projectiles"], json!(6));
    }
}
