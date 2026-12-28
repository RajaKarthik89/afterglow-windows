#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum AfterglowShaderMode {
    FluidSimulation = 0,
    LiquidChrome = 1,
    VolumetricLightSweep = 2,
    ProceduralGeometryTunnel = 3,
    Holographic = 4,
    SlitScan = 5,
    PixelSorting = 6,
    DigitalGlitch = 7,
    ShatterCaustics = 8,
    FrostedIridescent = 9,
}

impl AfterglowShaderMode {
    pub const ALL: [Self; 10] = [
        Self::FluidSimulation,
        Self::LiquidChrome,
        Self::VolumetricLightSweep,
        Self::ProceduralGeometryTunnel,
        Self::Holographic,
        Self::SlitScan,
        Self::PixelSorting,
        Self::DigitalGlitch,
        Self::ShatterCaustics,
        Self::FrostedIridescent,
    ];

    pub fn from_i32(mode: i32) -> Option<Self> {
        match mode {
            0 => Some(Self::FluidSimulation),
            1 => Some(Self::LiquidChrome),
            2 => Some(Self::VolumetricLightSweep),
            3 => Some(Self::ProceduralGeometryTunnel),
            4 => Some(Self::Holographic),
            5 => Some(Self::SlitScan),
            6 => Some(Self::PixelSorting),
            7 => Some(Self::DigitalGlitch),
            8 => Some(Self::ShatterCaustics),
            9 => Some(Self::FrostedIridescent),
            _ => None,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "desktop", derive(bytemuck::Pod, bytemuck::Zeroable))]
pub struct ShaderUniforms {
    pub time: f32,
    pub resolution_x: f32,
    pub resolution_y: f32,
    pub bass: f32,
    pub mid: f32,
    pub high: f32,
    pub beat: f32,
    pub intensity: f32,
    pub mode: i32,
    pub accent_r: f32,
    pub accent_g: f32,
    pub accent_b: f32,
    pub secondary_r: f32,
    pub secondary_g: f32,
    pub secondary_b: f32,
    pub bg_r: f32,
    pub bg_g: f32,
    pub bg_b: f32,
    pub line_progress: f32,
    pub complexity: f32,
}

const _: () = assert!(std::mem::size_of::<ShaderUniforms>() == 80);

pub const AFTERGLOW_WGSL_SOURCE: &str = include_str!("../../shaders/afterglow.wgsl");

#[cfg(feature = "desktop")]
pub struct ShaderBackgroundPipeline {
    pipeline: wgpu::RenderPipeline,
    uniform_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

#[cfg(feature = "desktop")]
impl ShaderBackgroundPipeline {
    pub fn new(device: &wgpu::Device, target_format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Afterglow 10-Mode WGSL Shader"),
            source: wgpu::ShaderSource::Wgsl(AFTERGLOW_WGSL_SOURCE.into()),
        });

        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Afterglow Shader Uniforms"),
            size: std::mem::size_of::<ShaderUniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Afterglow Shader BGL"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: std::num::NonZeroU64::new(
                        std::mem::size_of::<ShaderUniforms>() as u64,
                    ),
                },
                count: None,
            }],
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Afterglow Shader BG"),
            layout: &bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Afterglow Shader Layout"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Afterglow Shader Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        Self {
            pipeline,
            uniform_buffer,
            bind_group,
        }
    }

    pub fn update(&self, queue: &wgpu::Queue, uniforms: &ShaderUniforms) {
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(uniforms));
    }

    pub fn render<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, viewport: [f32; 4]) {
        pass.set_viewport(viewport[0], viewport[1], viewport[2], viewport[3], 0.0, 1.0);
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.draw(0..3, 0..1);
    }
}
