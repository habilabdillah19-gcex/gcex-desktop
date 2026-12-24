//! Renderer 3D blok (wgpu) yang digambar di dalam panel egui lewat paint-callback.

use eframe::egui;
use eframe::egui_wgpu::{self, wgpu};
use glam::Mat4;
use std::sync::Arc;

/// jumlah sampel antialias (sama untuk `NativeOptions::multisampling` dan semua pipeline)
pub const MSAA: u32 = 4;
pub const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

const SHADER: &str = r#"
struct U { mvp: mat4x4<f32>, cahaya: vec4<f32>, potong: vec4<f32>, blok: vec4<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct VO { @builtin(position) p: vec4<f32>, @location(0) c: vec3<f32>, @location(1) w: vec3<f32> };
@vertex fn vs(@location(0) pos: vec3<f32>, @location(1) n: vec3<f32>, @location(2) col: vec3<f32>) -> VO {
  var o: VO;
  o.p = u.mvp * vec4<f32>(pos, 1.0);
  o.w = pos;
  let l = 0.55 + 0.45 * abs(dot(normalize(n), normalize(u.cahaya.xyz)));
  o.c = col * l;
  return o;
}
@fragment fn fs(i: VO) -> @location(0) vec4<f32> {
  // bidang potong "Lihat di 3D" sayatan: buang bagian di depan bidang (normal nol = tanpa potong)
  if (dot(u.potong.xyz, u.potong.xyz) > 0.0 && dot(u.potong.xyz, i.w) + u.potong.w < 0.0) { discard; }
  return vec4<f32>(i.c, 1.0);
}
// blok tambang transparan (penggeser Lapisan): keburaman = u.blok.z
@fragment fn fs_a(i: VO) -> @location(0) vec4<f32> {
  if (dot(u.potong.xyz, u.potong.xyz) > 0.0 && dot(u.potong.xyz, i.w) + u.potong.w < 0.0) { discard; }
  return vec4<f32>(i.c, u.blok.z);
}
@vertex fn vs_garis(@location(0) pos: vec3<f32>) -> VO {
  var o: VO;
  o.p = u.mvp * vec4<f32>(pos, 1.0);
  o.w = pos;
  o.p.z = o.p.z - 0.0005 * o.p.w;
  o.c = vec3<f32>(0.12, 0.09, 0.05);
  return o;
}
@vertex fn vs_gw(@location(0) pos: vec3<f32>, @location(1) col: vec3<f32>) -> VO {
  var o: VO;
  o.p = u.mvp * vec4<f32>(pos, 1.0);
  o.w = pos;
  o.p.z = o.p.z - 0.0008 * o.p.w;
  o.c = col;
  return o;
}
// block model: satu kotak satuan per instansi (pusat, ukuran, warna); u.blok = (skala celah, keburaman)
struct VB { @builtin(position) p: vec4<f32>, @location(0) c: vec3<f32>, @location(1) w: vec3<f32> };
@vertex fn vs_kotak(@builtin(vertex_index) i: u32, @location(0) pos: vec3<f32>, @location(1) uk: vec3<f32>, @location(2) col: vec3<f32>) -> VB {
  let sisi = i / 6u;
  var sudut = array<vec2<f32>, 6>(vec2(-0.5, -0.5), vec2(0.5, -0.5), vec2(0.5, 0.5), vec2(-0.5, -0.5), vec2(0.5, 0.5), vec2(-0.5, 0.5));
  let q = sudut[i % 6u];
  let t = select(-0.5, 0.5, sisi % 2u == 1u);
  var k: vec3<f32>;
  var n: vec3<f32>;
  switch sisi / 2u {
    case 0u: { k = vec3(t, q.x, q.y); n = vec3(1.0, 0.0, 0.0); }
    case 1u: { k = vec3(q.x, t, q.y); n = vec3(0.0, 1.0, 0.0); }
    default: { k = vec3(q.x, q.y, t); n = vec3(0.0, 0.0, 1.0); }
  }
  var o: VB;
  o.w = pos + k * uk * u.blok.x;
  o.p = u.mvp * vec4<f32>(o.w, 1.0);
  o.c = col * (0.55 + 0.45 * abs(dot(n, normalize(u.cahaya.xyz))));
  return o;
}
@fragment fn fs_kotak(i: VB) -> @location(0) vec4<f32> {
  if (dot(u.potong.xyz, u.potong.xyz) > 0.0 && dot(u.potong.xyz, i.w) + u.potong.w < 0.0) { discard; }
  return vec4<f32>(i.c, u.blok.y);
}
// ortofoto: foto × bayangan relief di atas segitiga topografi yang sama, di bawah garis kontur
struct F { op: vec4<f32> };
@group(1) @binding(0) var foto: texture_2d<f32>;
@group(1) @binding(1) var smp: sampler;
@group(1) @binding(2) var<uniform> f: F;
struct VF { @builtin(position) p: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) c: f32, @location(2) w: vec3<f32> };
@vertex fn vs_foto(@location(0) pos: vec3<f32>, @location(1) uv: vec2<f32>, @location(2) c: f32) -> VF {
  var o: VF;
  o.p = u.mvp * vec4<f32>(pos, 1.0);
  o.p.z = o.p.z - 0.0002 * o.p.w;
  o.uv = uv;
  o.c = c;
  o.w = pos;
  return o;
}
@fragment fn fs_foto(i: VF) -> @location(0) vec4<f32> {
  let q = textureSample(foto, smp, i.uv);
  if (any(i.uv < vec2<f32>(0.0)) || any(i.uv > vec2<f32>(1.0))) { discard; }
  if (dot(u.potong.xyz, u.potong.xyz) > 0.0 && dot(u.potong.xyz, i.w) + u.potong.w < 0.0) { discard; }
  return vec4<f32>(q.rgb * i.c, q.a * f.op.x);
}
"#;

/// satu ortofoto: gambar (diunggah sekali per `id`) dan segitiga tempelannya (pos 3, uv 2, cerah 1)
pub struct Foto {
    pub id: u64,
    pub w: u32,
    pub h: u32,
    pub rgba: Arc<Vec<u8>>,
    pub verts: Vec<f32>,
}
struct FotoGpu {
    id: u64,
    bg: wgpu::BindGroup,
    ubuf: wgpu::Buffer,
    vbuf: Option<wgpu::Buffer>,
    n: u32,
}

/// Sumber daya GPU yang disimpan di `callback_resources` egui.
pub struct Gpu {
    pipa: wgpu::RenderPipeline,
    pipa_a: wgpu::RenderPipeline,
    pipa_garis_a: wgpu::RenderPipeline,
    pipa_garis: wgpu::RenderPipeline,
    /// Garis berwarna lapisan impor (topografi, desain, batas block model).
    pipa_gw: wgpu::RenderPipeline,
    gwbuf: Option<wgpu::Buffer>,
    n_gw: u32,
    gbuf: Option<wgpu::Buffer>,
    n_garis: u32,
    ubuf: wgpu::Buffer,
    bg: wgpu::BindGroup,
    vbuf: Option<wgpu::Buffer>,
    n_vert: u32,
    versi: u64,
    /// Model alat (diunggah tiap frame).
    dbuf: Option<wgpu::Buffer>,
    n_din: u32,
    /// block model: padat (menulis kedalaman) dan tembus pandang
    pipa_kotak: [wgpu::RenderPipeline; 2],
    kbuf: Option<wgpu::Buffer>,
    n_kotak: u32,
    versi_kotak: u64,
    pipa_foto: wgpu::RenderPipeline,
    bgl_foto: wgpu::BindGroupLayout,
    smp: wgpu::Sampler,
    foto: Vec<FotoGpu>,
}

pub fn pasang(rs: &egui_wgpu::RenderState) {
    let dev = &rs.device;
    let sm = dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("blok"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
    let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        }],
    });
    let pl = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&bgl)], immediate_size: 0 });
    let atr = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x3];
    let atr_g = wgpu::vertex_attr_array![0 => Float32x3];
    let atr_gw = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3];
    let buat = |vs: &str, stride: u64, atr: &[wgpu::VertexAttribute], topo: wgpu::PrimitiveTopology, padat: bool| {
        dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("blok"),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &sm,
                entry_point: Some(vs),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout { array_stride: stride, step_mode: wgpu::VertexStepMode::Vertex, attributes: atr })],
            },
            primitive: wgpu::PrimitiveState { topology: topo, cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(padat),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState { count: MSAA, ..Default::default() },
            fragment: Some(wgpu::FragmentState {
                module: &sm,
                entry_point: Some(if padat { "fs" } else { "fs_a" }),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: rs.target_format,
                    blend: (!padat).then_some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    };
    let pipa = buat("vs", 36, &atr, wgpu::PrimitiveTopology::TriangleList, true);
    let pipa_a = buat("vs", 36, &atr, wgpu::PrimitiveTopology::TriangleList, false);
    let pipa_garis_a = buat("vs_garis", 12, &atr_g, wgpu::PrimitiveTopology::LineList, false);
    let pipa_garis = buat("vs_garis", 12, &atr_g, wgpu::PrimitiveTopology::LineList, true);
    let pipa_gw = buat("vs_gw", 24, &atr_gw, wgpu::PrimitiveTopology::LineList, true);
    let bgl_foto = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("ortofoto"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
                count: None,
            },
            wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            },
        ],
    });
    let pl_foto = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&bgl), Some(&bgl_foto)], immediate_size: 0 });
    let atr_f = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Float32];
    let pipa_foto = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("ortofoto"),
        layout: Some(&pl_foto),
        vertex: wgpu::VertexState {
            module: &sm,
            entry_point: Some("vs_foto"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout { array_stride: 24, step_mode: wgpu::VertexStepMode::Vertex, attributes: &atr_f })],
        },
        primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleList, cull_mode: None, ..Default::default() },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::LessEqual),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState { count: MSAA, ..Default::default() },
        fragment: Some(wgpu::FragmentState {
            module: &sm,
            entry_point: Some("fs_foto"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState { format: rs.target_format, blend: Some(wgpu::BlendState::ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })],
        }),
        multiview_mask: None,
        cache: None,
    });
    let smp = dev.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });
    let pipa_kotak = [true, false].map(|padat| {
        dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("block model"),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &sm,
                entry_point: Some("vs_kotak"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout { array_stride: 36, step_mode: wgpu::VertexStepMode::Instance, attributes: &atr })],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(padat),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState { count: MSAA, ..Default::default() },
            fragment: Some(wgpu::FragmentState {
                module: &sm,
                entry_point: Some("fs_kotak"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: rs.target_format,
                    blend: (!padat).then_some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    });
    let ubuf = dev.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 112,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let bg = dev.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &bgl,
        entries: &[wgpu::BindGroupEntry { binding: 0, resource: ubuf.as_entire_binding() }],
    });
    rs.renderer.write().callback_resources.insert(Gpu {
        pipa,
        pipa_a,
        pipa_garis_a,
        pipa_garis,
        pipa_gw,
        gwbuf: None,
        n_gw: 0,
        gbuf: None,
        n_garis: 0,
        ubuf,
        bg,
        vbuf: None,
        n_vert: 0,
        versi: u64::MAX,
        dbuf: None,
        n_din: 0,
        pipa_kotak,
        kbuf: None,
        n_kotak: 0,
        versi_kotak: 0,
        pipa_foto,
        bgl_foto,
        smp,
        foto: Vec::new(),
    });
}

impl FotoGpu {
    fn baru(dev: &wgpu::Device, q: &wgpu::Queue, bgl: &wgpu::BindGroupLayout, smp: &wgpu::Sampler, f: &Foto) -> FotoGpu {
        let ukuran = wgpu::Extent3d { width: f.w, height: f.h, depth_or_array_layers: 1 };
        let tex = dev.create_texture(&wgpu::TextureDescriptor {
            label: Some("ortofoto"),
            size: ukuran,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        q.write_texture(tex.as_image_copy(), &f.rgba, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(f.w * 4), rows_per_image: None }, ukuran);
        let ubuf = dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let bg = dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&tex.create_view(&Default::default())) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(smp) },
                wgpu::BindGroupEntry { binding: 2, resource: ubuf.as_entire_binding() },
            ],
        });
        FotoGpu { id: f.id, bg, ubuf, vbuf: None, n: 0 }
    }
}

/// Data satu frame: matriks kamera + (bila berubah) isi vertex baru.
pub struct Gambar {
    pub mvp: Mat4,
    pub versi: u64,
    /// Vertex terjalin: pos(3) nrm(3) col(3) — hanya diunggah bila `versi` berubah.
    pub verts: Arc<Vec<f32>>,
    /// vertex sebelum ini = permukaan & lainnya (selalu padat); sesudahnya = blok tambang (memakai `blok_op`)
    pub n_padat: u32,
    pub blok_op: f32,
    /// Garis batas blok: pasangan titik pos(3).
    pub garis: Arc<Vec<f32>>,
    /// Segitiga dinamis (model loader & hauler), format sama dengan `verts`; diunggah setiap frame.
    pub dinamis: Arc<Vec<f32>>,
    /// Garis lapisan impor: pasangan titik pos(3) col(3) — diunggah bersama `verts`.
    pub garis_warna: Arc<Vec<f32>>,
    /// bidang potong (lokal): n·p + d ≥ 0 dipertahankan; n = 0 → tanpa potong
    pub potong: [f32; 4],
    /// block model: pusat 3, ukuran 3, warna 3 per blok — diunggah bila `versi_kotak` berubah; `kotak` = (skala celah, keburaman)
    pub kotak: Arc<Vec<f32>>,
    pub versi_kotak: u64,
    pub kotak_atur: [f32; 2],
    /// ortofoto yang tampil (tempelan ikut `versi`) dan keburamannya
    pub foto: Arc<Vec<Foto>>,
    pub foto_op: Vec<f32>,
}

impl egui_wgpu::CallbackTrait for Gambar {
    fn prepare(
        &self,
        dev: &wgpu::Device,
        q: &wgpu::Queue,
        _sd: &egui_wgpu::ScreenDescriptor,
        _enc: &mut wgpu::CommandEncoder,
        res: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let g: &mut Gpu = res.get_mut().expect("Gpu terpasang");
        let versi_baru = g.versi != self.versi;
        if versi_baru {
            g.versi = self.versi;
            g.n_vert = (self.verts.len() / 9) as u32;
            g.vbuf = (g.n_vert > 0).then(|| {
                let b = dev.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("blok"),
                    size: (self.verts.len() * 4) as u64,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                q.write_buffer(&b, 0, bytemuck::cast_slice(&self.verts));
                b
            });
            g.n_garis = (self.garis.len() / 3) as u32;
            g.gbuf = (g.n_garis > 0).then(|| {
                let b = dev.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("garis"),
                    size: (self.garis.len() * 4) as u64,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                q.write_buffer(&b, 0, bytemuck::cast_slice(&self.garis));
                b
            });
            g.n_gw = (self.garis_warna.len() / 6) as u32;
            g.gwbuf = (g.n_gw > 0).then(|| {
                let b = dev.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("garis impor"),
                    size: (self.garis_warna.len() * 4) as u64,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                q.write_buffer(&b, 0, bytemuck::cast_slice(&self.garis_warna));
                b
            });
        }
        if versi_baru {
            let mut lama = std::mem::take(&mut g.foto);
            for f in self.foto.iter() {
                let mut q2 = match lama.iter().position(|x| x.id == f.id) {
                    Some(i) => lama.swap_remove(i),
                    None => FotoGpu::baru(dev, q, &g.bgl_foto, &g.smp, f),
                };
                q2.n = (f.verts.len() / 6) as u32;
                q2.vbuf = (q2.n > 0).then(|| {
                    let b = dev.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("ortofoto"),
                        size: (f.verts.len() * 4) as u64,
                        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    });
                    q.write_buffer(&b, 0, bytemuck::cast_slice(&f.verts));
                    b
                });
                g.foto.push(q2);
            }
        }
        for (f, op) in g.foto.iter().zip(&self.foto_op) {
            q.write_buffer(&f.ubuf, 0, bytemuck::cast_slice(&[*op, 0.0, 0.0, 0.0]));
        }
        if g.versi_kotak != self.versi_kotak {
            g.versi_kotak = self.versi_kotak;
            g.n_kotak = (self.kotak.len() / 9) as u32;
            g.kbuf = (g.n_kotak > 0).then(|| {
                let b = dev.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("block model"),
                    size: (self.kotak.len() * 4) as u64,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                q.write_buffer(&b, 0, bytemuck::cast_slice(&self.kotak));
                b
            });
        }
        g.n_din = (self.dinamis.len() / 9) as u32;
        if g.n_din > 0 {
            let perlu = (self.dinamis.len() * 4) as u64;
            if g.dbuf.as_ref().is_none_or(|b| b.size() < perlu) {
                g.dbuf = Some(dev.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("alat"),
                    size: perlu.next_power_of_two(),
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }));
            }
            q.write_buffer(g.dbuf.as_ref().expect("dbuf"), 0, bytemuck::cast_slice(&self.dinamis));
        }
        let mut u = [0f32; 28];
        u[24..26].copy_from_slice(&self.kotak_atur);
        u[26] = self.blok_op;
        u[20..24].copy_from_slice(&self.potong);
        u[..16].copy_from_slice(&self.mvp.to_cols_array());
        u[16..19].copy_from_slice(&ps_core::topowarna::CAHAYA);
        q.write_buffer(&g.ubuf, 0, bytemuck::cast_slice(&u));
        Vec::new()
    }

    fn paint(&self, info: egui::PaintCallbackInfo, rp: &mut wgpu::RenderPass<'static>, res: &egui_wgpu::CallbackResources) {
        let g: &Gpu = res.get().expect("Gpu terpasang");
        let v = info.viewport_in_pixels();
        if v.width_px <= 0 || v.height_px <= 0 {
            return;
        }
        rp.set_viewport(v.left_px as f32, v.top_px as f32, v.width_px as f32, v.height_px as f32, 0.0, 1.0);
        rp.set_bind_group(0, &g.bg, &[]);
        if let Some(gw) = &g.gwbuf {
            rp.set_pipeline(&g.pipa_gw);
            rp.set_vertex_buffer(0, gw.slice(..));
            rp.draw(0..g.n_gw, 0..1);
        }
        let op = self.kotak_atur[1];
        let kotak = |rp: &mut wgpu::RenderPass<'static>, padat: bool| {
            if let Some(kb) = g.kbuf.as_ref().filter(|_| op > 0.0 && (op >= 1.0) == padat) {
                rp.set_pipeline(&g.pipa_kotak[!padat as usize]);
                rp.set_vertex_buffer(0, kb.slice(..));
                rp.draw(0..36, 0..g.n_kotak);
            }
        };
        kotak(rp, true);
        let Some(vb) = &g.vbuf else { return kotak(rp, false) };
        rp.set_pipeline(&g.pipa);
        rp.set_vertex_buffer(0, vb.slice(..));
        let padat = self.blok_op >= 1.0;
        rp.draw(0..if padat { g.n_vert } else { self.n_padat.min(g.n_vert) }, 0..1);
        if g.n_din > 0
            && let Some(db) = &g.dbuf
        {
            rp.set_vertex_buffer(0, db.slice(..));
            rp.draw(0..g.n_din, 0..1);
        }
        for (f, op) in g.foto.iter().zip(&self.foto_op) {
            if let Some(vb) = f.vbuf.as_ref().filter(|_| *op > 0.0) {
                rp.set_pipeline(&g.pipa_foto);
                rp.set_bind_group(1, &f.bg, &[]);
                rp.set_vertex_buffer(0, vb.slice(..));
                rp.draw(0..f.n, 0..1);
            }
        }
        if !padat && self.blok_op > 0.0 && self.n_padat < g.n_vert {
            rp.set_pipeline(&g.pipa_a);
            rp.set_vertex_buffer(0, vb.slice(..));
            rp.draw(self.n_padat..g.n_vert, 0..1);
        }
        if let Some(gb) = g.gbuf.as_ref().filter(|_| self.blok_op > 0.0) {
            rp.set_pipeline(if padat { &g.pipa_garis } else { &g.pipa_garis_a });
            rp.set_vertex_buffer(0, gb.slice(..));
            rp.draw(0..g.n_garis, 0..1);
        }
        kotak(rp, false);
    }
}
