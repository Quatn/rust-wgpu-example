pub enum GradientStage {
    R,
    G,
    B,
}

pub struct RGB {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub stage: GradientStage,
    stage_phase: bool,
}

impl Default for RGB {
    fn default() -> Self {
        Self {
            r: 0.,
            g: 0.,
            b: 0.,
            stage: GradientStage::R,
            stage_phase: true,
        }
    }
}

impl RGB {
    pub fn validate(&mut self) {
        if self.r > 1. {
            self.r = 1.
        }

        if self.r < 0. {
            self.r = 0.
        }

        if self.g > 1. {
            self.g = 1.
        }

        if self.g < 0. {
            self.g = 0.
        }

        if self.b > 1. {
            self.b = 1.
        }

        if self.b < 0. {
            self.b = 0.
        }
    }

    pub fn gradient_move(&mut self, step: f64) {
        match self.stage {
            GradientStage::R => {
                self.r += step * if self.stage_phase { 1. } else { -1. };

                if self.r >= 1. || self.r <= 0. {
                    self.stage = GradientStage::G;
                    self.stage_phase = !self.stage_phase;
                }
            }
            GradientStage::G => {
                self.g += step * if self.stage_phase { 1. } else { -1. };

                if self.g >= 1. || self.g <= 0. {
                    self.stage = GradientStage::B;
                    self.stage_phase = !self.stage_phase;
                }
            }
            GradientStage::B => {
                self.b += step * if self.stage_phase { 1. } else { -1. };

                if self.b >= 1. || self.b <= 0. {
                    self.stage = GradientStage::R;
                    self.stage_phase = !self.stage_phase;
                }
            }
        }

        self.validate();
    }
}
