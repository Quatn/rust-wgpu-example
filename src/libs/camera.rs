use std::f32;

use crate::libs::math::vector::slice_based;

pub struct Camera {
    position: [f32; 3],
    target: [f32; 3],
    up: [f32; 3],
    aspect: f32,
    fovy: f32,
    znear: f32,
    zfar: f32,
}

impl Camera {
    pub fn new(w: u32, h: u32, fovy: f32, znear: f32, zfar: f32) -> Self {
        Self {
            position: [0., 0., 0.],
            target: [0., 0., 1.],
            up: [0., 1., 0.],
            aspect: (h as f32) / (w as f32),
            fovy: fovy,
            znear: znear,
            zfar: zfar,
        }
    }

    /// Safe way to set position, includes validation logic
    pub fn set_position(&mut self, position: &[f32; 3]) -> Result<(), String> {
        if self.target[0] == position[0]
            && self.target[1] == position[1]
            && self.target[2] == position[2]
        {
            return Err("Position must not be in the exact location as target".into());
        }
        self.position = position.to_owned();
        Ok(())
    }

    pub fn get_position(&self) -> &[f32; 3] {
        &self.position
    }

    /// Unsafe way to set position, consider using set_position()
    pub fn get_position_mut(&mut self) -> &mut [f32; 3] {
        &mut self.position
    }

    /// Safe way to set target, includes validation logic
    pub fn set_target(&mut self, target: &[f32; 3]) -> Result<(), String> {
        if self.position[0] == target[0]
            && self.position[1] == target[1]
            && self.position[2] == target[2]
        {
            return Err("Target must not be in the exact location as position".into());
        }
        self.target = target.to_owned();
        Ok(())
    }

    pub fn get_target(&self) -> &[f32; 3] {
        &self.target
    }

    pub fn build_view_projection_matrix(&self) -> [[f32; 4]; 4] {
        let target_vector: [f32; 3] = [
            self.target[0] - self.position[0],
            self.target[1] - self.position[1],
            self.target[2] - self.position[2],
        ];
        let k_cam = slice_based::normalize(target_vector);
        let i_cam = slice_based::normalize(slice_based::cross(self.up, k_cam));
        let j_cam = slice_based::normalize(slice_based::cross(k_cam, i_cam));

        /*
                println!("Debug:");
                for axis in target_vector {
                    print!("{} ", axis);
                }
                println!();

                for axis in i_cam {
                    print!("{} ", axis);
                }
                println!();

                for axis in j_cam {
                    print!("{} ", axis);
                }
                println!();

                for axis in k_cam {
                    print!("{} ", axis);
                }
                println!();
        */

        let p = 1. / (f32::tan(self.fovy / 2.));
        let z_scale = 1. / (self.zfar - self.znear);

        let aspect_p = self.aspect * p;

        #[rustfmt::skip]
        let projection_matrix: [[f32; 4]; 4] = [
            [aspect_p * i_cam[0], p * j_cam[0], z_scale * k_cam[0], k_cam[0]],
            [aspect_p * i_cam[1], p * j_cam[1], z_scale * k_cam[1], k_cam[1]],
            [aspect_p * i_cam[2], p * j_cam[2], z_scale * k_cam[2], k_cam[2]],
            [ 
                - aspect_p * 
                (i_cam[0] * self.position[0]
                + i_cam[1] * self.position[1]
                + i_cam[2] * self.position[2])
                , - p * 
                (j_cam[0] * self.position[0]
                + j_cam[1] * self.position[1]
                + j_cam[2] * self.position[2])
                , - z_scale * 
                (k_cam[0] * self.position[0]
                + k_cam[1] * self.position[1]
                + k_cam[2] * self.position[2]
                + self.znear)
                , - (k_cam[0] * self.position[0]
                + k_cam[1] * self.position[1]
                + k_cam[2] * self.position[2])
            ],
        ];

        return projection_matrix;
    }
}
