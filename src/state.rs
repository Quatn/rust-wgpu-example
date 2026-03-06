use crate::{
    data::example_cube::{INDICES, VERTICES},
    libs::{
        camera::Camera,
        camera_uniform::CameraUniform,
        math::{self, matrix::Matrix, vector::slice_based},
        rgb::RGB,
        vertex::Vertex,
    },
};
use anyhow::anyhow;
use std::{
    io::{self, Write},
    sync::Arc,
};
use wgpu::util::DeviceExt;

use winit::{
    application::ApplicationHandler,
    event::*,
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::Window,
};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

// This will store the state of our game
pub struct State {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    is_surface_configured: bool,
    render_pipeline: wgpu::RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    num_vertices: u32,
    num_indices: u32,
    cube_vertices: Vec<Vertex>,
    camera: Camera,
    camera_uniform: CameraUniform,
    camera_buffer: wgpu::Buffer,
    camera_bind_group: wgpu::BindGroup,
    pub window: Arc<Window>,
    pub tint: RGB,
}

impl State {
    // We don't need this to be async right now,
    // but we will in the next tutorial
    pub async fn new(window: Arc<Window>) -> anyhow::Result<State> {
        let size = window.inner_size();

        // The instance is a handle to our GPU
        // BackendBit::PRIMARY => Vulkan + Metal + DX12 + Browser WebGPU
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            #[cfg(not(target_arch = "wasm32"))]
            backends: wgpu::Backends::PRIMARY,
            #[cfg(target_arch = "wasm32")]
            backends: wgpu::Backends::GL,
            ..Default::default()
        });

        let surface = instance.create_surface(window.clone()).unwrap();

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await?;

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: None,
                required_features: wgpu::Features::empty(),
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                // WebGL doesn't support all of wgpu's features, so if
                // we're building for the web we'll have to disable some.
                required_limits: if cfg!(target_arch = "wasm32") {
                    wgpu::Limits::downlevel_webgl2_defaults()
                } else {
                    wgpu::Limits::default()
                },
                memory_hints: Default::default(),
                trace: wgpu::Trace::Off,
            })
            .await?;

        let surface_caps = surface.get_capabilities(&adapter);
        // Shader code in this tutorial assumes an sRGB surface texture. Using a different
        // one will result in all the colors coming out darker. If you want to support non
        // sRGB surfaces, you'll need to account for that when drawing to the frame.
        let surface_format = surface_caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });

        let mut camera = Camera::new(config.width, config.height, f32::to_radians(90.), 1., 100.);
        if camera.set_position(&[0., 0., -20.]).is_err() {
            return Err(anyhow!("Unable to set camera position in config step"));
        };
        if camera.set_target(&[0., 0., 0.]).is_err() {
            return Err(anyhow!("Unable to set target position in config step"));
        };

        let mut camera_uniform = CameraUniform::new();
        camera_uniform.update_view_proj(&camera);

        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Camera Buffer"),
            contents: bytemuck::cast_slice(&[camera_uniform]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let camera_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
                label: Some("camera_bind_group_layout"),
            });

        let camera_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &camera_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
            label: Some("camera_bind_group"),
        });

        let render_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Render Pipeline Layout"),
                bind_group_layouts: &[&camera_bind_group_layout],
                immediate_size: 0,
            });

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Render Pipeline"),
            layout: Some(&render_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"), // 1.
                buffers: &[Vertex::desc()],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                // 3.
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    // 4.
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList, // 1.
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw, // 2.
                cull_mode: Some(wgpu::Face::Back),
                // Setting this to anything other than Fill requires Features::NON_FILL_POLYGON_MODE
                polygon_mode: wgpu::PolygonMode::Fill,
                // Requires Features::DEPTH_CLIP_CONTROL
                unclipped_depth: false,
                // Requires Features::CONSERVATIVE_RASTERIZATION
                conservative: false,
            },
            depth_stencil: None, // 1.
            multisample: wgpu::MultisampleState {
                count: 1,                         // 2.
                mask: !0,                         // 3.
                alpha_to_coverage_enabled: false, // 4.
            },
            multiview_mask: None, // 5.
            cache: None,          // 6.
        });

        let cube_vertices = VERTICES.to_vec();

        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Vertex Buffer"),
            contents: bytemuck::cast_slice(cube_vertices.as_slice()),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let num_vertices = VERTICES.len() as u32;

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Index Buffer"),
            contents: bytemuck::cast_slice(INDICES),
            usage: wgpu::BufferUsages::INDEX,
        });

        let num_indices = INDICES.len() as u32;

        Ok(Self {
            surface,
            device,
            queue,
            config,
            is_surface_configured: false,
            window,
            camera,
            camera_uniform,
            camera_buffer,
            camera_bind_group,
            render_pipeline,
            vertex_buffer,
            index_buffer,
            num_vertices,
            num_indices,
            cube_vertices,
            tint: RGB::default(),
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
            self.is_surface_configured = true;
        }
    }

    pub fn update(&mut self) {
        self.camera_uniform.update_view_proj(&self.camera);
        self.queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::cast_slice(&[self.camera_uniform]),
        );
    }

    pub fn render(&mut self) -> Result<(), wgpu::SurfaceError> {
        self.window.request_redraw();

        // We can't render unless the surface is configured
        if !self.is_surface_configured {
            return Ok(());
        }

        let output = self.surface.get_current_texture()?;

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    depth_slice: None,
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: self.tint.r,
                            g: self.tint.g,
                            b: self.tint.b,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });

            render_pass.set_pipeline(&self.render_pipeline); // 2.
            render_pass.set_bind_group(0, &self.camera_bind_group, &[]);
            render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16); // 1.
            render_pass.draw_indexed(0..self.num_indices, 0, 0..1); // 2.
            // render_pass.draw(0..self.num_vertices, 0..1);
        }

        // submit will accept anything that implements IntoIter
        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }

    fn transform_camera_position(&mut self, mat: &Matrix) -> Result<(), String> {
        let mut vec = self.camera.get_position().to_vec();
        vec.push(1.);
        let position = Matrix::from_vec(vec![vec]);

        match position {
            Ok(p) => match p.dot(mat) {
                Ok(result) => {
                    let (rows, cols) = result.shape();
                    if rows == 1 && cols == 4 {
                        let res_vec = &result.as_slice()[0];

                        if self
                            .camera
                            .set_position(&[res_vec[0], res_vec[1], res_vec[2]])
                            .is_err()
                        {
                            return Err(format!("Unable to set new location"));
                        }
                    }
                }
                Err(e) => {
                    return Err(format!("Position transform error: {}", e));
                }
            },
            Err(e) => {
                return Err(format!("Unable to get location: {}", e));
            }
        };

        Ok(())
    }

    pub fn handle_key(&mut self, event_loop: &ActiveEventLoop, code: KeyCode, is_pressed: bool) {
        match (code, is_pressed) {
            (KeyCode::Escape, true) => event_loop.exit(),

            (KeyCode::KeyW, true) => {
                let rad = f32::to_radians(-2.);
                let sin_theta = f32::sin(rad);
                let cos_theta = f32::cos(rad);
                let rotation_matrix = Matrix::from_vec(vec![
                    vec![1., 0., 0., 0.],
                    vec![0., cos_theta, sin_theta, 0.],
                    vec![0., -sin_theta, cos_theta, 0.],
                    vec![0., 0., 0., 1.],
                ]);

                match rotation_matrix {
                    Ok(mat) => {
                        if self.transform_camera_position(&mat).is_err() {
                            println!("Key handling error: W - Unable to transform camera position");
                        }
                    }
                    Err(e) => {
                        println!("Key handling error: W - {}", e);
                    }
                }
            }

            (KeyCode::KeyS, true) => {
                let rad = f32::to_radians(2.);
                let sin_theta = f32::sin(rad);
                let cos_theta = f32::cos(rad);
                let rotation_matrix = Matrix::from_vec(vec![
                    vec![1., 0., 0., 0.],
                    vec![0., cos_theta, sin_theta, 0.],
                    vec![0., -sin_theta, cos_theta, 0.],
                    vec![0., 0., 0., 1.],
                ]);

                match rotation_matrix {
                    Ok(mat) => {
                        if self.transform_camera_position(&mat).is_err() {
                            println!("Key handling error: S - Unable to transform camera position");
                        }
                    }
                    Err(e) => {
                        println!("Key handling error: S - {}", e);
                    }
                }
            }

            (KeyCode::KeyA, true) => {
                let rad = f32::to_radians(-2.);
                let sin_theta = f32::sin(rad);
                let cos_theta = f32::cos(rad);
                let rotation_matrix = Matrix::from_vec(vec![
                    vec![cos_theta, 0., -sin_theta, 0.],
                    vec![0., 1., 0., 0.],
                    vec![sin_theta, 0., cos_theta, 0.],
                    vec![0., 0., 0., 1.],
                ]);

                match rotation_matrix {
                    Ok(mat) => {
                        if self.transform_camera_position(&mat).is_err() {
                            println!("Key handling error: W - Unable to transform camera position");
                        }
                    }
                    Err(e) => {
                        println!("Key handling error: W - {}", e);
                    }
                }
            }

            (KeyCode::KeyD, true) => {
                let rad = f32::to_radians(2.);
                let sin_theta = f32::sin(rad);
                let cos_theta = f32::cos(rad);
                let rotation_matrix = Matrix::from_vec(vec![
                    vec![cos_theta, 0., -sin_theta, 0.],
                    vec![0., 1., 0., 0.],
                    vec![sin_theta, 0., cos_theta, 0.],
                    vec![0., 0., 0., 1.],
                ]);

                match rotation_matrix {
                    Ok(mat) => {
                        if self.transform_camera_position(&mat).is_err() {
                            println!("Key handling error: S - Unable to transform camera position");
                        }
                    }
                    Err(e) => {
                        println!("Key handling error: S - {}", e);
                    }
                }
            }

            (KeyCode::KeyM, true) => {
                self.tint.gradient_move(0.1);
            }

            (KeyCode::KeyP, true) => {
                let cam_position = self.camera.get_position();
                let target_position = self.camera.get_target();

                print!("Position: ");
                for axis in cam_position {
                    print!("{} ", axis)
                }
                print!(", Target: ");
                for axis in target_position {
                    print!("{} ", axis)
                }
                println!();
                println!("Simulated vertex positions:");
                let mut vertices: Vec<Matrix> = vec![];

                for v in VERTICES {
                    let mut vec = v.position.to_vec();
                    vec.push(1.);
                    match Matrix::from_vec(vec![vec]) {
                        Ok(m) => {
                            print!("{}", m);
                            vertices.push(m);
                        }
                        Err(e) => {
                            print!("Counld not setup vertex: ");
                            for axis in v.position {
                                print!("{} ", axis)
                            }
                            println!("to Simulate and print. {}", e);
                        }
                    }
                }

                let mut cam_vec = cam_position.to_vec();
                cam_vec.push(1.);

                match Matrix::from_vec(vec![cam_vec]) {
                    Ok(m) => {
                        print!("{}", m);
                        vertices.push(m);
                    }
                    Err(e) => {
                        print!("Counld not setup vertex: cam_position");
                        println!("to Simulate and print. {}", e);
                    }
                }

                println!("Simulated translation matrix:");
                let translation_matrix = match Matrix::from_vec(vec![
                    vec![1., 0., 0., 0.],
                    vec![0., 1., 0., 0.],
                    vec![0., 0., 1., 0.],
                    vec![-cam_position[0], -cam_position[1], -cam_position[2], 1.],
                ]) {
                    Ok(mat) => mat,
                    Err(e) => {
                        println!(
                            "Counld not setup translation matrix, stopping debug prints: {}",
                            e
                        );
                        return;
                    }
                };

                print!("{}", translation_matrix);

                println!("Simulated translated vertex positions:");

                for vertex in vertices.iter() {
                    match vertex.dot(&translation_matrix) {
                        Ok(m) => {
                            print!("{}", m);
                        }
                        Err(e) => {
                            print!("Counld not transform vertex: ");
                            print!("{} ", vertex);
                            println!("{}", e);
                        }
                    }
                }

                println!("Simulated rotation matrix:");

                let up: [f32; 3] = [0., 1., 0.];
                let target_vector: [f32; 3] = [
                    target_position[0] - cam_position[0],
                    target_position[1] - cam_position[1],
                    target_position[2] - cam_position[2],
                ];
                let k_cam = slice_based::normalize(target_vector);
                let i_cam = slice_based::normalize(slice_based::cross(up, k_cam));
                let j_cam = slice_based::normalize(slice_based::cross(k_cam, i_cam));

                let rotation_matrix = match Matrix::from_vec(vec![
                    vec![i_cam[0], i_cam[1], i_cam[2], 0.],
                    vec![j_cam[0], j_cam[1], j_cam[2], 0.],
                    vec![k_cam[0], k_cam[1], k_cam[2], 0.],
                    vec![0., 0., 0., 1.],
                ]) {
                    Ok(mat) => mat,
                    Err(e) => {
                        println!(
                            "Counld not setup rotation matrix, stopping debug prints: {}",
                            e
                        );
                        return;
                    }
                };

                print!("{}", rotation_matrix);

                println!("Simulated lookAt matrix:");

                let look_at_matrix = match Matrix::from_vec(vec![
                    vec![i_cam[0], i_cam[1], i_cam[2], 0.],
                    vec![j_cam[0], j_cam[1], j_cam[2], 0.],
                    vec![k_cam[0], k_cam[1], k_cam[2], 0.],
                    vec![
                        -(i_cam[0] * cam_position[0]
                            + j_cam[0] * cam_position[1]
                            + k_cam[0] * cam_position[2]),
                        -(i_cam[1] * cam_position[0]
                            + j_cam[1] * cam_position[1]
                            + k_cam[1] * cam_position[2]),
                        -(i_cam[2] * cam_position[0]
                            + j_cam[2] * cam_position[1]
                            + k_cam[2] * cam_position[2]),
                        1.,
                    ],
                ]) {
                    Ok(mat) => mat,
                    Err(e) => {
                        println!(
                            "Counld not setup lookAt matrix, stopping debug prints: {}",
                            e
                        );
                        return;
                    }
                };

                print!("{}", look_at_matrix);

                println!("Calculated version:");

                let look_at_matrix_calculated = match translation_matrix.dot(&rotation_matrix) {
                    Ok(mat) => mat,
                    Err(e) => {
                        println!(
                            "Counld not calculate lookAt matrix, stopping debug prints: {}",
                            e
                        );
                        return;
                    }
                };

                print!("{}", look_at_matrix_calculated);

                println!("Simulated transformed vertex positions:");

                for vertex in vertices.iter() {
                    match vertex.dot(&look_at_matrix) {
                        Ok(m) => {
                            print!("{}", m);
                        }
                        Err(e) => {
                            print!("Counld not transform vertex: ");
                            print!("{} ", vertex);
                            println!("{}", e);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}
