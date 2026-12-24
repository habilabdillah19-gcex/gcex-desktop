//! Renderer 3D blok (wgpu) yang digambar di dalam panel egui lewat paint-callback.

use eframe::egui;
use eframe::egui_wgpu::{self, wgpu};
use glam::Mat4;
use std::sync::Arc;

/// jumlah sampel antialias (sama untuk `NativeOptions::multisampling` dan semua pipeline)
pub const MSAA: u32 = 4;
pub const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

const SHADER: &str = r#"
struct U { mvp: mat4x4<f32>, cahaya: vec4<f32>, potong: vec4<f32> };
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
"#;

/// Sumber daya GPU yang disimpan di `callback_resources` egui.
pub struct Gpu {
    pipa: wgpu::RenderPipeline,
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
    let buat = |vs: &str, stride: u64, atr: &[wgpu::VertexAttribute], topo: wgpu::PrimitiveTopology| {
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
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState { count: MSAA, ..Default::default() },
            fragment: Some(wgpu::FragmentState {
                module: &sm,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(rs.target_format.into())],
            }),
            multiview_mask: None,
            cache: None,
        })
    };
    let pipa = buat("vs", 36, &atr, wgpu::PrimitiveTopology::TriangleList);
    let pipa_garis = buat("vs_garis", 12, &atr_g, wgpu::PrimitiveTopology::LineList);
    let pipa_gw = buat("vs_gw", 24, &atr_gw, wgpu::PrimitiveTopology::LineList);
    let ubuf = dev.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 96,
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
    });
}

/// Data satu frame: matriks kamera + (bila berubah) isi vertex baru.
pub struct Gambar {
    pub mvp: Mat4,
    pub versi: u64,
    /// Vertex terjalin: pos(3) nrm(3) col(3) — hanya diunggah bila `versi` berubah.
    pub verts: Arc<Vec<f32>>,
    /// Garis batas blok: pasangan titik pos(3).
    pub garis: Arc<Vec<f32>>,
    /// Segitiga dinamis (model loader & hauler), format sama dengan `verts`; diunggah setiap frame.
    pub dinamis: Arc<Vec<f32>>,
    /// Garis lapisan impor: pasangan titik pos(3) col(3) — diunggah bersama `verts`.
    pub garis_warna: Arc<Vec<f32>>,
    /// bidang potong (lokal): n·p + d ≥ 0 dipertahankan; n = 0 → tanpa potong
    pub potong: [f32; 4],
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
        if g.versi != self.versi {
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
        let mut u = [0f32; 24];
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
        let Some(vb) = &g.vbuf else { return };
        rp.set_pipeline(&g.pipa);
        rp.set_vertex_buffer(0, vb.slice(..));
        rp.draw(0..g.n_vert, 0..1);
        if g.n_din > 0
            && let Some(db) = &g.dbuf
        {
            rp.set_vertex_buffer(0, db.slice(..));
            rp.draw(0..g.n_din, 0..1);
        }
        if let Some(gb) = &g.gbuf {
            rp.set_pipeline(&g.pipa_garis);
            rp.set_vertex_buffer(0, gb.slice(..));
            rp.draw(0..g.n_garis, 0..1);
        }
    }
}
