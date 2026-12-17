//! The map editor core: a brush-based map document (the source of truth the 3D view draws),
//! brush geometry and CSG, GoldSrc .map read/write, undo/redo and pre-compile checks.
//! Pure Rust with no routes yet; see docs/TOOLS-EDITOR.md for how the UI will drive it.
#![allow(dead_code)]

pub mod bulk; // P5
pub mod collision; // a model entity's Collision (Content Browser models)
pub mod checks;
pub mod fgd;
pub mod doc;
pub mod extrude; // Parity A: pull a new brush out of a face
pub mod geom;
pub mod history;
pub mod io; // P5: what triggers what
pub mod mapfile;
pub mod math;
pub mod ops;
pub mod paths; // 2.0 (editor parity): path_corner / path_track chains
pub mod prefab;
pub mod ramp; // surf ramps from a path
pub mod rmf; // P5: Hammer .rmf and J.A.C.K. .jmf import
pub mod rmfwrite; // 2.0: and export, for the round trip with J.A.C.K. and Hammer
pub mod ol; // 2.0: Hammer (.ol) and J.A.C.K. (.jol) prefab libraries
pub mod shapes;
pub mod shear; // Parity A: skew the selection
pub mod terrain; // the terrain tool: heightfield ground from brushes
pub mod texture;
pub mod triangulate; // 2.0: split invalid solids into valid brushes (J.A.C.K.'s Triangulate)
pub mod vertex;
pub mod walk; // Timings: where players can walk, and how long it takes
