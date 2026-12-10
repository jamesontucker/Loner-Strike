//! The Career "game feel" core content (made by `scripts/career-feel-assets/`) loads with the
//! app's own readers: the trophy model with `goldsrc::mdl`, every sound with
//! `tools::soundconv::parse_wav`.

use super::mdl::{bone_matrices, rotate, transform, Model, SEQ_LOOPING};
use crate::tools::soundconv::parse_wav;

fn game_file(rel: &str) -> Vec<u8> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/game").join(rel);
    std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

#[test]
fn trophy_model() {
    let m = Model::parse(game_file("models/lonerstrike/career/trophy.mdl")).expect("trophy.mdl parses");
    assert_eq!(m.bones.len(), 1);
    assert_eq!((m.bones[0].name.as_str(), m.bones[0].parent), ("root", -1));
    assert_eq!(m.sequences.len(), 1);
    let s = &m.sequences[0];
    assert_eq!((s.name.as_str(), s.frames, s.blends, s.group), ("idle", 1, 1, 0));
    assert!(s.flags & SEQ_LOOPING != 0 && s.fps > 0.0);
    assert_eq!(m.groups, 1);

    // gold and plinth, plus silver for the finalists' skin
    assert_eq!(m.textures.len(), 3);
    for t in &m.textures {
        assert!(t.width.is_power_of_two() && t.height.is_power_of_two(), "{} is {}x{}", t.name, t.width, t.height);
        assert_eq!((t.pixels.len(), t.palette.len()), ((t.width * t.height) as usize, 768));
    }
    assert_eq!(m.skins, vec![vec![0, 1], vec![2, 1]]);

    assert_eq!(m.bodyparts.len(), 1);
    assert_eq!(m.bodyparts[0].models.len(), 1);
    let sm = &m.bodyparts[0].models[0];
    assert_eq!(sm.meshes.len(), 2);
    let tris: usize = sm.meshes.iter().map(|x| x.tris.len()).sum();
    assert!((600..=1500).contains(&tris), "{tris} triangles");

    // the bounding box: standing on its origin, about 40 units tall, and it holds every vertex
    let [lo, hi] = m.bbox;
    assert!(lo[2] == 0.0 && (36.0..=44.0).contains(&hi[2]), "bbox {lo:?} {hi:?}");
    let mats = bone_matrices(&m.bones, &m.pose(0, 0).unwrap());
    let (mut agree, mut disagree) = (0, 0);
    for mesh in &sm.meshes {
        let tex = m.texture_for(0, mesh.skin_ref).expect("each mesh has a texture");
        let (w, h) = (m.textures[tex].width as i16, m.textures[tex].height as i16);
        for t in &mesh.tris {
            for c in t {
                let v = transform(&mats[0], sm.verts[c.vert as usize]);
                assert!((0..3).all(|k| v[k] >= lo[k] - 0.01 && v[k] <= hi[k] + 0.01), "vertex {v:?} outside the bbox");
                assert!((0..=w).contains(&c.s) && (0..=h).contains(&c.t), "s/t {} {} outside {w}x{h}", c.s, c.t);
            }
            // every triangle faces the way its normals say (outward faces)
            let at = |i: usize| transform(&mats[0], sm.verts[t[i].vert as usize]);
            let (a, b, c) = (at(0), at(1), at(2));
            let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let x = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            let n = rotate(&mats[0], sm.norms[t[0].norm as usize]);
            if x[0] * n[0] + x[1] * n[1] + x[2] * n[2] > 0.0 {
                agree += 1;
            } else {
                disagree += 1;
            }
        }
    }
    assert_eq!(disagree, 0, "{disagree} triangles face away from their normals ({agree} right)");
}

#[test]
fn career_sounds() {
    for (name, looped) in [("shutter", false), ("cheer", false), ("cheer_lan", false), ("crowd_loop", true), ("clutch_tick", true)] {
        let b = game_file(&format!("sound/lonerstrike/career/{name}.wav"));
        assert!(b.len() < 900 * 1024, "{name}.wav is {} bytes", b.len());
        let w = parse_wav(&b).unwrap_or_else(|| panic!("{name}.wav doesn't parse"));
        assert_eq!((w.format, w.channels, w.rate, w.bits), (1, 1, 22050, 16), "{name}.wav");
        assert!(w.frames > 0);
        if looped {
            assert_eq!(w.marks.cues.first().map(|c| c.1), Some(0), "{name}.wav loops from sample 0");
        } else {
            assert!(w.marks.cues.is_empty(), "{name}.wav plays once");
        }
    }
    let frames = |n: &str| parse_wav(&game_file(&format!("sound/lonerstrike/career/{n}.wav"))).unwrap().frames;
    assert_eq!(frames("clutch_tick"), 22050, "exactly one second");
    assert!((12 * 22050..=20 * 22050).contains(&frames("crowd_loop")));
}
