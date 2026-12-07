//! Shared timing for liquid transfer and the bottle animation.

const TRANSFER_START: f32 = 0.20;
const TRANSFER_END: f32 = 0.80;

pub fn transferred_fraction(progress: f32) -> f32 {
    ((progress - TRANSFER_START) / (TRANSFER_END - TRANSFER_START)).clamp(0.0, 1.0)
}

pub fn is_transferring(progress: f32) -> bool {
    (TRANSFER_START..TRANSFER_END).contains(&progress)
}

pub fn bottle_travel(progress: f32) -> f32 {
    let travel = (progress / TRANSFER_START)
        .min((1.0 - progress) / (1.0 - TRANSFER_END))
        .clamp(0.0, 1.0);
    travel * travel * (3.0 - 2.0 * travel)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emission_only_runs_at_the_held_pose() {
        for (progress, emits, travel) in [
            (0.0, false, 0.0),
            (0.1, false, 0.5),
            (0.2, true, 1.0),
            (0.5, true, 1.0),
            (0.8, false, 1.0),
            (0.9, false, 0.5),
            (1.0, false, 0.0),
        ] {
            assert_eq!(is_transferring(progress), emits);
            assert!((bottle_travel(progress) - travel).abs() < 0.001);
        }
    }
}
