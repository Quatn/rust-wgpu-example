pub mod slice_based {
    pub fn normalize(v: [f32; 3]) -> [f32; 3] {
        let length = f32::sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
        let lengtho = 1. / length;
        [v[0] * lengtho, v[1] * lengtho, v[2] * lengtho]
    }

    pub fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        // a x b = s = s1.i + s2.j + s3.k
        // s1 = a2.b3 - a3.b2
        // s2 = a3.b1 - a1.b3
        // s3 = a1.b2 - a2.b1
        let s1: f32 = a[1] * b[2] - a[2] * b[1];
        let s2: f32 = a[2] * b[0] - a[0] * b[2];
        let s3: f32 = a[0] * b[1] - a[1] * b[0];
        [s1, s2, s3]
    }
}
