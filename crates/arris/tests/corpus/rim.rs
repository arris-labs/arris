//! Split rim recipe expectations shared by the corpus and STEP round trips.

use arris_topo::{Edge, EdgeId, Face, FaceId, Shape};

pub(crate) enum Rim {
    Refusal([Shape; 2]),
    Control { extra_oracle_loops: usize },
}

pub(crate) fn expectation(name: &str, variant: &str) -> Option<Rim> {
    let edge = |id| Edge::forward(EdgeId::new(id, 0)).shape();
    let witness = match name {
        "blend/split-side-dec12-1-17" => [edge(68), edge(43)],
        "blend/split-side-dec13-2-35" => [edge(84), edge(87)],
        "blend/split-side-dec13-0-91" => [edge(70), edge(44)],
        "blend/split-side-dec13-1-110" => [edge(64), edge(30)],
        "blend/split-side-dec14-1-52" => [edge(33), Face::forward(FaceId::new(20, 0)).shape()],
        _ => return None,
    };

    if variant == "nominal" || name.ends_with("14-1-52") {
        return Some(Rim::Refusal(witness));
    }
    // OCCT splits a loop on the tangent seam in these two recipes.
    let extra_oracle_loops = usize::from(name.ends_with("12-1-17") || name.ends_with("13-0-91"));
    Some(Rim::Control { extra_oracle_loops })
}
