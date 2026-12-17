//! Small CPU bubble system for the gas animation.
//!
//! This is deliberately separate from the pour-stream particles in task 4:
//! gas bubbles spawn inside the flask and at the delivery-tube outlet, rise to
//! the liquid surface and disappear.

use computer_graphics_co2_lab::experiment::ExperimentConfig;

use super::math::Vec3;

const MAX_BUBBLES: usize = 96;
const FLASK_RATE_PER_SECOND: f32 = 22.0;
const BEAKER_RATE_PER_SECOND: f32 = 12.0;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Bubble {
    pub position: Vec3,
    pub radius: f32,
    from_flask: bool,
    origin: Vec3,
    phase: f32,
    speed: f32,
    age: f32,
    max_age: f32,
    surface_y: f32,
}

pub(crate) struct BubbleSystem {
    bubbles: Vec<Bubble>,
    // Eight recent surface impacts per vessel, packed as x, z, age and radius.
    impacts: [[f32; 4]; 16],
    next_impact: [usize; 2],
    spawn_accumulator: f32,
    rng: u32,
}

impl BubbleSystem {
    pub fn new() -> Self {
        Self {
            bubbles: Vec::new(),
            impacts: [[0.; 4]; 16],
            next_impact: [0; 2],
            spawn_accumulator: 0.0,
            rng: 0x1234_5678,
        }
    }

    pub fn reset(&mut self) {
        self.bubbles.clear();
        self.impacts.fill([0.; 4]);
        self.next_impact = [0; 2];
        self.spawn_accumulator = 0.0;
    }

    pub fn impacts(&self) -> &[f32] {
        self.impacts.as_flattened()
    }

    pub fn bubbles(&self) -> &[Bubble] {
        &self.bubbles
    }

    pub fn update(
        &mut self,
        dt: f32,
        gas_active: bool,
        config: &ExperimentConfig,
        flask_surface_y: f32,
    ) {
        if !gas_active {
            self.reset();
            return;
        }

        let dt = dt.clamp(0.0, 0.1);
        for hit in &mut self.impacts {
            hit[2] += dt;
            if hit[2] > 0.38 {
                hit[3] = 0.;
            }
        }
        for bubble in &mut self.bubbles {
            bubble.age += dt;
            let rise = bubble.speed * bubble.age;
            let phase = bubble.phase + bubble.age * (11.0 + bubble.radius);
            let drift = (rise * 0.12).min(1.6);
            bubble.position =
                bubble.origin + Vec3::new(phase.sin() * drift, rise, phase.cos() * drift * 0.65);
        }
        self.bubbles.retain(|bubble| {
            if bubble.position.y + bubble.radius < bubble.surface_y {
                return bubble.age <= bubble.max_age;
            }
            let vessel = usize::from(!bubble.from_flask);
            let slot = &mut self.next_impact[vessel];
            self.impacts[vessel * 8 + *slot] =
                [bubble.position.x, bubble.position.z, 0., bubble.radius];
            *slot = (*slot + 1) % 8;
            false
        });

        let [flask_x, flask_y, flask_z] = config.flask_base_mm;
        let [outlet_x, outlet_y, outlet_z] = config.delivery_outlet_mm;
        let beaker_surface_y = config.beaker_base_mm[1] + config.beaker_initial_liquid_y_mm;

        self.spawn_accumulator += (FLASK_RATE_PER_SECOND + BEAKER_RATE_PER_SECOND) * dt;
        while self.spawn_accumulator >= 1.0 && self.bubbles.len() < MAX_BUBBLES {
            self.spawn_accumulator -= 1.0;
            let from_flask = self.random() < 0.65;
            let phase = self.random() * std::f32::consts::TAU;
            let (origin, radius, surface_y) = if from_flask {
                // Most nucleation occurs around the central bed of marble chips.
                let r = 4.0 + 12.0 * self.random();
                (
                    Vec3::new(
                        flask_x + r * phase.cos(),
                        flask_y + 6.0 + self.random() * 3.0,
                        flask_z + r * phase.sin(),
                    ),
                    0.65 + self.random().powi(2) * 1.75,
                    flask_surface_y,
                )
            } else {
                (
                    Vec3::new(
                        outlet_x + phase.cos() * 1.2,
                        outlet_y,
                        outlet_z + phase.sin() * 1.2,
                    ),
                    1.0 + self.random() * 1.1,
                    beaker_surface_y,
                )
            };
            if origin.y + radius < surface_y {
                self.bubbles.push(Bubble {
                    position: origin,
                    from_flask,
                    origin,
                    phase,
                    radius,
                    speed: 16.0 + radius * 10.0,
                    age: 0.0,
                    max_age: 3.0,
                    surface_y,
                });
            }
        }
    }

    fn random(&mut self) -> f32 {
        self.rng = self.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((self.rng >> 8) & 0x00ff_ffff) as f32 / 16_777_216.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gas_off_clears_all_bubbles() {
        let config = ExperimentConfig::default();
        let mut system = BubbleSystem::new();
        system.update(0.1, true, &config, 25.0);
        assert!(!system.bubbles().is_empty());
        system.update(0.1, false, &config, 25.0);
        assert!(system.bubbles().is_empty());
    }

    #[test]
    fn bubbles_rise_towards_the_surface() {
        let config = ExperimentConfig::default();
        let mut system = BubbleSystem::new();
        system.update(0.1, true, &config, 60.0);
        let start: Vec<f32> = system.bubbles().iter().map(|b| b.position.y).collect();
        system.update(0.1, true, &config, 60.0);
        let end: Vec<f32> = system.bubbles().iter().map(|b| b.position.y).collect();
        assert!(end.len() >= start.len());
        for (before, after) in start.iter().zip(&end) {
            assert!(after > before);
        }
    }

    #[test]
    fn impacts_stay_in_their_vessel_and_reset_with_the_experiment() {
        let config = ExperimentConfig::default();
        let mut system = BubbleSystem::new();
        for _ in 0..60 {
            system.update(0.025, true, &config, 25.);
            assert!(
                system
                    .bubbles()
                    .iter()
                    .all(|b| b.position.y + b.radius < b.surface_y)
            );
        }
        for (vessel, hits) in system.impacts.chunks_exact(8).enumerate() {
            let center = if vessel == 0 {
                config.flask_base_mm
            } else {
                config.beaker_base_mm
            };
            assert!(hits.iter().any(|h| h[3] > 0.));
            assert!(
                hits.iter()
                    .filter(|h| h[3] > 0.)
                    .all(|h| (h[0] - center[0]).abs() < 20.)
            );
        }
        system.reset();
        assert!(system.impacts().iter().all(|&v| v == 0.));
    }

    #[test]
    fn reset_clears_bubbles() {
        let config = ExperimentConfig::default();
        let mut system = BubbleSystem::new();
        system.update(0.1, true, &config, 25.0);
        system.reset();
        assert!(system.bubbles().is_empty());
    }

    #[test]
    fn bubble_count_is_capped() {
        let config = ExperimentConfig::default();
        let mut system = BubbleSystem::new();
        for _ in 0..200 {
            system.update(0.1, true, &config, 60.0);
            assert!(system.bubbles().len() <= MAX_BUBBLES);
        }
    }
}
