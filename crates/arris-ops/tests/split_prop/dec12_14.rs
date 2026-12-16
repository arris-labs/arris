//! First cap coedges from Dec 12–14. Preserve the printed unit vectors and rotations.
use super::*;
use arris_debug::prop::body::MultiTool;
use arris_io::native;
use arris_math::nalgebra::{Quaternion, Unit};
use arris_topo::EdgeId;
use proptest::strategy::ValueTree;

const CONTROL_RADIUS: f64 = 0.025;
const NOMINAL_RADIUS: f64 = 0.05;

fn draw_12_1_17() -> Case {
    Case {
        cut: MultiCut {
            target: MultiTarget::Rounded {
                extent: Vec3::new(13.5418652051597, 4.347368302644319, 12.754901178134299),
                corner: 1.4573962684837891,
            },
            tools: vec![
                MultiTool {
                    through: (0.1, 0.1, 0.1),
                    direction: Unit::new_unchecked(Vec3::new(1.0, 0.0, 0.0)),
                    radius: 0.1,
                },
                MultiTool {
                    through: (0.5171085839655646, 0.6041014783903349, 0.7855612678031845),
                    direction: Unit::new_unchecked(Vec3::new(
                        -0.657439190845759,
                        0.5109327023622365,
                        -0.5538244162159122,
                    )),
                    radius: 0.25886981067825937,
                },
            ],
            pose: Isometry::new(
                Unit::new_unchecked(Quaternion::new(0.0, 0.0, 1.0, 0.0)),
                Vec3::new(0.0, 0.0, 0.0),
            ),
        },
        kind: Kind::Drilled(2),
        at: [
            -0.2240650509225911,
            -0.2907077952226038,
            -0.16686236544475463,
        ],
        turn: Unit::new_unchecked(Quaternion::new(
            0.7021458944808989,
            0.5517707549990472,
            -0.052347942371036876,
            -0.4469897870431925,
        )),
    }
}

#[test]
fn split_side_dec12_14_12_1_17_control() {
    replay(
        &draw_12_1_17(),
        "12_1_17_control",
        true,
        Edge::forward(EdgeId::new(98, 0)).reversed(),
        CONTROL_RADIUS,
        None,
    );
}

#[test]
fn split_side_dec12_14_12_1_17() {
    replay(
        &draw_12_1_17(),
        "12_1_17",
        true,
        Edge::forward(EdgeId::new(98, 0)).reversed(),
        NOMINAL_RADIUS,
        Some([98, 73].map(|id| Edge::forward(EdgeId::new(id, 0)).shape())),
    );
}

fn draw_13_2_35() -> Case {
    Case {
        cut: MultiCut {
            target: MultiTarget::Box {
                extent: Vec3::new(18.66634055748096, 13.458447623177012, 14.523987302571854),
            },
            tools: vec![
                MultiTool {
                    through: (0.8052333513055839, 0.20766392036034081, 0.40260691395953074),
                    direction: Unit::new_unchecked(Vec3::new(
                        0.9748421933809199,
                        0.039220638268851866,
                        0.21941841203067036,
                    )),
                    radius: 0.39692684997588823,
                },
                MultiTool {
                    through: (0.836346991113015, 0.1, 0.2692237976590215),
                    direction: Unit::new_unchecked(Vec3::new(
                        0.3850356977313211,
                        -0.7593106375498172,
                        -0.5245901897445711,
                    )),
                    radius: 0.23209407026102283,
                },
            ],
            pose: Isometry::new(
                Unit::new_unchecked(Quaternion::new(0.0, 0.0, 1.0, 0.0)),
                Vec3::new(0.0, 0.0, 0.0),
            ),
        },
        kind: Kind::Drilled(2),
        at: [
            0.2407899779966684,
            -0.2720981594148052,
            -0.29018241770537323,
        ],
        turn: Unit::new_unchecked(Quaternion::new(
            -0.6789209265414401,
            0.42092546552541904,
            -0.600209905558709,
            0.040449935049732745,
        )),
    }
}

#[test]
fn split_side_dec12_14_13_2_35_control() {
    replay(
        &draw_13_2_35(),
        "13_2_35_control",
        false,
        Edge::forward(EdgeId::new(104, 0)).reversed(),
        CONTROL_RADIUS,
        None,
    );
}

#[test]
fn split_side_dec12_14_13_2_35() {
    replay(
        &draw_13_2_35(),
        "13_2_35",
        false,
        Edge::forward(EdgeId::new(104, 0)).reversed(),
        NOMINAL_RADIUS,
        Some([104, 108].map(|id| Edge::forward(EdgeId::new(id, 0)).shape())),
    );
}

fn draw_13_0_91() -> Case {
    Case {
        cut: MultiCut {
            target: MultiTarget::Rounded {
                extent: Vec3::new(12.00930279589678, 6.555384194188023, 9.601795659744601),
                corner: 2.4223877749001943,
            },
            tools: vec![
                MultiTool {
                    through: (0.1, 0.1, 0.1),
                    direction: Unit::new_unchecked(Vec3::new(1.0, 0.0, 0.0)),
                    radius: 0.1,
                },
                MultiTool {
                    through: (0.7550131633204992, 0.10221171544450394, 0.8863114676169677),
                    direction: Unit::new_unchecked(Vec3::new(
                        0.28006729840003536,
                        0.5551116743709342,
                        -0.783207084584916,
                    )),
                    radius: 0.3488042756112935,
                },
            ],
            pose: Isometry::new(
                Unit::new_unchecked(Quaternion::new(0.0, 0.0, 1.0, 0.0)),
                Vec3::new(0.0, 0.0, 0.0),
            ),
        },
        kind: Kind::Drilled(2),
        at: [0.2735339638599281, 0.1012059443257881, -0.27386350723750097],
        turn: Unit::new_unchecked(Quaternion::new(
            0.6254189103981298,
            0.3818739151757486,
            0.35420175223382305,
            0.5810031137087397,
        )),
    }
}

#[test]
fn split_side_dec12_14_13_0_91_control() {
    replay(
        &draw_13_0_91(),
        "13_0_91_control",
        true,
        Edge::forward(EdgeId::new(99, 0)),
        CONTROL_RADIUS,
        None,
    );
}

#[test]
fn split_side_dec12_14_13_0_91() {
    replay(
        &draw_13_0_91(),
        "13_0_91",
        true,
        Edge::forward(EdgeId::new(99, 0)),
        NOMINAL_RADIUS,
        Some([100, 75].map(|id| Edge::forward(EdgeId::new(id, 0)).shape())),
    );
}

fn draw_13_1_110() -> Case {
    Case {
        cut: MultiCut {
            target: MultiTarget::Rounded {
                extent: Vec3::new(7.248574829294601, 1.0475297417693394, 3.58430894051026),
                corner: 0.2104105986583191,
            },
            tools: vec![
                MultiTool {
                    through: (0.699796175754421, 0.7659214464742957, 0.18702661790476263),
                    direction: Unit::new_unchecked(Vec3::new(
                        -0.515484546682108,
                        0.6953410387098068,
                        0.5007759199661149,
                    )),
                    radius: 0.30034235762088635,
                },
                MultiTool {
                    through: (0.1, 0.1, 0.1),
                    direction: Unit::new_unchecked(Vec3::new(1.0, 0.0, 0.0)),
                    radius: 0.1,
                },
            ],
            pose: Isometry::new(
                Unit::new_unchecked(Quaternion::new(0.0, 0.0, 1.0, 0.0)),
                Vec3::new(0.0, 0.0, 0.0),
            ),
        },
        kind: Kind::Drilled(1),
        at: [
            -0.0895586459605776,
            -0.10130839379855355,
            -0.20907120604114068,
        ],
        turn: Unit::new_unchecked(Quaternion::new(
            0.18164721159062192,
            -0.7806754546349689,
            -0.5902356505623884,
            0.09577056884570875,
        )),
    }
}

#[test]
fn split_side_dec12_14_13_1_110_control() {
    replay(
        &draw_13_1_110(),
        "13_1_110_control",
        false,
        Edge::forward(EdgeId::new(97, 0)),
        CONTROL_RADIUS,
        None,
    );
}

#[test]
fn split_side_dec12_14_13_1_110() {
    replay(
        &draw_13_1_110(),
        "13_1_110",
        false,
        Edge::forward(EdgeId::new(97, 0)),
        NOMINAL_RADIUS,
        Some([97, 63].map(|id| Edge::forward(EdgeId::new(id, 0)).shape())),
    );
}

fn draw_14_1_52() -> Case {
    Case {
        cut: MultiCut {
            target: MultiTarget::Cylinder {
                radius: 2.08589075152386,
                height: 7.492583280210612,
            },
            tools: vec![
                MultiTool {
                    through: (0.1, 0.4420254329579745, 0.569989906612807),
                    direction: Unit::new_unchecked(Vec3::new(
                        -0.907274349617643,
                        0.23743284748317744,
                        -0.34710070219161643,
                    )),
                    radius: 0.19529840610322402,
                },
                MultiTool {
                    through: (0.1, 0.6337139073530742, 0.1),
                    direction: Unit::new_unchecked(Vec3::new(1.0, 0.0, 0.0)),
                    radius: 0.1,
                },
            ],
            pose: Isometry::new(
                Unit::new_unchecked(Quaternion::new(0.0, 0.0, 1.0, 0.0)),
                Vec3::new(0.0, 0.0, 0.0),
            ),
        },
        kind: Kind::Drilled(1),
        at: [
            -0.16272094989435268,
            -0.20428598695934003,
            0.12490881838696297,
        ],
        turn: Unit::new_unchecked(Quaternion::new(
            0.9232880262689133,
            -0.38356804260235594,
            0.020366080689515936,
            0.0,
        )),
    }
}

#[test]
fn split_side_dec12_14_14_1_52_control() {
    replay(
        &draw_14_1_52(),
        "14_1_52_control",
        false,
        Edge::forward(EdgeId::new(44, 0)),
        CONTROL_RADIUS,
        Some([
            Edge::forward(EdgeId::new(45, 0)).shape(),
            Face::forward(FaceId::new(32, 0)).shape(),
        ]),
    );
}

#[test]
fn split_side_dec12_14_14_1_52() {
    replay(
        &draw_14_1_52(),
        "14_1_52",
        false,
        Edge::forward(EdgeId::new(44, 0)),
        NOMINAL_RADIUS,
        Some([
            Edge::forward(EdgeId::new(45, 0)).shape(),
            Face::forward(FaceId::new(32, 0)).shape(),
        ]),
    );
}

fn replay(
    case: &Case,
    label: &str,
    positive: bool,
    expected: Edge,
    size: f64,
    refusal: Option<[Shape; 2]>,
) {
    let mut reached = false;
    exercise_sides(case, |model, halves, plane, side, rim| {
        if (side == halves.positive) != positive {
            return false;
        }
        assert_eq!(rim, expected);
        reached = true;
        assert_live_and_read_back(model, halves.positive, &halves.provenance, "positive half");
        assert_live_and_read_back(model, halves.negative, &halves.provenance, "negative half");
        let mut trial = model.clone();
        let made = fillet(&mut trial, side, &[rim], size);
        if let Some(dir) = std::env::var_os("ARRIS_SPLIT_RIM_CAPTURE") {
            capture_split_side_blend(
                &std::path::Path::new(&dir).join(label),
                &trial,
                halves,
                side,
                plane,
                rim,
                &made,
            );
        }
        assert_fillet_outcome(model, &trial, side, made, refusal, label);
        if size == CONTROL_RADIUS || size == NOMINAL_RADIUS {
            replay_under_rigid_poses(model, side, rim, size, refusal, label);
        }
        true
    })
    .unwrap();
    assert!(reached);
}

fn assert_fillet_outcome(
    before: &Model,
    after: &Model,
    side: Body,
    made: Made,
    refusal: Option<[Shape; 2]>,
    label: &str,
) {
    if let Some(entities) = refusal {
        assert_eq!(
            made.unwrap_err(),
            OpError::Degenerate {
                reason: Reason::Blend(BlendReason::TooLarge),
                entities: entities.to_vec(),
            },
            "{label}"
        );
        assert_eq!(
            native::to_bytes(after).unwrap(),
            native::to_bytes(before).unwrap(),
            "{label}"
        );
    } else {
        let (built, provenance) = made.unwrap_or_else(|error| panic!("{label}: {error}"));
        audit(after, &[side], built, &provenance).unwrap();
        assert_live_and_read_back(after, built, &provenance, label);
    }
}

fn replay_under_rigid_poses(
    model: &Model,
    side: Body,
    rim: Edge,
    size: f64,
    refusal: Option<[Shape; 2]>,
    label: &str,
) {
    let mut runner = prop::runner_with_seed(&[14; 32]);
    let poses = prop::pose_in(10.0);
    for pose in 1..=2 {
        let motion = poses.new_tree(&mut runner).unwrap().current();
        let label = format!("{label} pose {pose}");
        let mut operand = model.clone();
        let (posed_side, record) = transform(&mut operand, side, &motion).unwrap();
        audit(&operand, &[side], posed_side, &record).unwrap();
        assert_live_and_read_back(&operand, posed_side, &record, &label);
        let moved = |shape: Shape| {
            let &[copy] = record.modified_from(Shape::new(shape.id, Orientation::Forward)) else {
                panic!("{label}: expected one transformed copy of {shape:?}");
            };
            copy.oriented_by(shape.orientation)
        };
        let posed_rim = Edge::try_from(moved(rim.shape())).unwrap();
        let mut trial = operand.clone();
        let made = fillet(&mut trial, posed_side, &[posed_rim], size);
        assert_fillet_outcome(
            &operand,
            &trial,
            posed_side,
            made,
            refusal.map(|entities| entities.map(moved)),
            &label,
        );
    }
}

#[test]
fn split_side_dec12_14_13_2_35_limit() {
    let limit = 0.048706370;
    replay(
        &draw_13_2_35(),
        "13_2_35_below",
        false,
        Edge::forward(EdgeId::new(104, 0)).reversed(),
        limit - 0.0001,
        None,
    );
    replay(
        &draw_13_2_35(),
        "13_2_35_above",
        false,
        Edge::forward(EdgeId::new(104, 0)).reversed(),
        limit + 0.0001,
        Some([104, 108].map(|id| Edge::forward(EdgeId::new(id, 0)).shape())),
    );
}

#[test]
fn split_side_dec12_14_12_1_17_limit() {
    let limit = 0.036179826;
    replay(
        &draw_12_1_17(),
        "12_1_17_below",
        true,
        Edge::forward(EdgeId::new(98, 0)).reversed(),
        limit - 0.0001,
        None,
    );
    replay(
        &draw_12_1_17(),
        "12_1_17_above",
        true,
        Edge::forward(EdgeId::new(98, 0)).reversed(),
        limit + 0.0001,
        Some([98, 73].map(|id| Edge::forward(EdgeId::new(id, 0)).shape())),
    );
}

#[test]
fn split_side_dec12_14_13_0_91_limit() {
    let limit = 0.046447587;
    replay(
        &draw_13_0_91(),
        "13_0_91_below",
        true,
        Edge::forward(EdgeId::new(99, 0)),
        limit - 0.0001,
        None,
    );
    replay(
        &draw_13_0_91(),
        "13_0_91_above",
        true,
        Edge::forward(EdgeId::new(99, 0)),
        limit + 0.0001,
        Some([100, 75].map(|id| Edge::forward(EdgeId::new(id, 0)).shape())),
    );
}

#[test]
fn split_side_dec12_14_13_1_110_limit() {
    let limit = 0.042552014;
    replay(
        &draw_13_1_110(),
        "13_1_110_below",
        false,
        Edge::forward(EdgeId::new(97, 0)),
        limit - 0.0001,
        None,
    );
    replay(
        &draw_13_1_110(),
        "13_1_110_above",
        false,
        Edge::forward(EdgeId::new(97, 0)),
        limit + 0.0001,
        Some([97, 63].map(|id| Edge::forward(EdgeId::new(id, 0)).shape())),
    );
}
