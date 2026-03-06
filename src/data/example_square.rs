use crate::libs::vertex::Vertex;

const CUBE_LENGTH: f32 = 0.5;
const CUBE_HEIGHT: f32 = 0.5;
const CUBE_DEPTH: f32 = 0.5;
const FRAME_VWIDHT: f32 = 0.1;
const FRAME_HWIDHT: f32 = 0.1;
const FRAME_COLOR_1: [f32; 3] = [1., 0., 0.];
const FRAME_COLOR_2: [f32; 3] = [0., 1., 0.];
const FRAME_COLOR_3: [f32; 3] = [0., 0., 1.];

/*
*   A----B
*   |    |
*   |    |
*   D----C
*/

pub const VERTICES: &[Vertex] = &[
    Vertex {
        position: [CUBE_LENGTH / 2., -CUBE_HEIGHT / 2., 0.5 - CUBE_DEPTH], // +x -y -z
        color: FRAME_COLOR_1,
    }, // 0 A
    Vertex {
        position: [CUBE_LENGTH / 2., -CUBE_HEIGHT / 2., 0.5 + CUBE_DEPTH], // +x -y +z
        color: FRAME_COLOR_1,
    }, // 1 B
    Vertex {
        position: [-CUBE_LENGTH / 2., -CUBE_HEIGHT / 2., 0.5 + CUBE_DEPTH], // -x -y +z
        color: FRAME_COLOR_1,
    }, // 2 C
    Vertex {
        position: [-CUBE_LENGTH / 2., -CUBE_HEIGHT / 2., 0.5 - CUBE_DEPTH], // -x -y -z
        color: FRAME_COLOR_1,
    }, // 3 D
    Vertex {
        position: [CUBE_LENGTH / 2., CUBE_HEIGHT / 2., 0.5 - CUBE_DEPTH], // +x +y -z
        color: FRAME_COLOR_2,
    }, // 4 E
    Vertex {
        position: [CUBE_LENGTH / 2., CUBE_HEIGHT / 2., 0.5 + CUBE_DEPTH], // +x +y +z
        color: FRAME_COLOR_2,
    }, // 5 F
    Vertex {
        position: [-CUBE_LENGTH / 2., CUBE_HEIGHT / 2., 0.5 + CUBE_DEPTH], // -x +y +z
        color: FRAME_COLOR_2,
    }, // 6 G
    Vertex {
        position: [-CUBE_LENGTH / 2., CUBE_HEIGHT / 2., 0.5 - CUBE_DEPTH], // -x +y -z
        color: FRAME_COLOR_2,
    }, // 7 H
];

// A B C: 0 1 2
// A C D: 0 2 3
// A E F: 0 4 5
// A F B: 0 5 1
// A D H: 0 3 7
// A H E: 0 7 4
// G E H: 6 4 7
// G F E: 6 5 4
// G D C: 6 3 2
// G H D: 6 7 3
// G B F: 6 1 7
// G C B: 6 2 1
#[rustfmt::skip]
pub const INDICES: &[u16] = &[
    0, 1, 2,
    0, 2, 3,
    0, 4, 5,
    0, 5, 1,
    0, 3, 7,
    0, 7, 4,
    6, 4, 7,
    6, 5, 4,
    6, 3, 2,
    6, 7, 3,
    6, 1, 7,
    6, 2, 1,
];
