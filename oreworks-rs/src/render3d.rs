//! Renderer 3D wgpu: menggambar ke tekstur sendiri (MSAA 4×) yang lalu
//! ditampilkan egui sebagai gambar, atau dibaca balik ke PNG (mode tanpa jendela).

use crate::kamera::Kamera;
use crate::scene::{MeshCpu, Topologi, Vertex};
use crate::scene_lapangan::Gambar;
use eframe::wgpu;
use wgpu::util::DeviceExt;

pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const SAMPEL: u32 = 4;

const SHADER: &str = r#"
struct U { vp: mat4x4<f32>, eye: vec4<f32>, light: vec4<f32>, layar: vec4<f32>, klip: array<vec4<f32>, 4>, nklip: vec4<f32> };
@group(0) @binding(0) var<uniform> u: U;
// Slicing "Potong 3D": buang fragmen di luar slab (dot(n, p) + d < 0 untuk salah satu bidang)
fn potong(wp: vec3<f32>) -> bool {
  let n = i32(u.nklip.x);
  for (var i = 0; i < n; i = i + 1) {
    if (dot(u.klip[i].xyz, wp) + u.klip[i].w < 0.0) { return true; }
  }
  return false;
}
// tema gelap: hitam / abu tua netral diangkat ke u.nklip.y supaya terlihat di latar gelap (0 = mati); warna data tidak diubah
fn angkat(c: vec3<f32>) -> vec3<f32> {
  let a = max(c.r, max(c.g, c.b));
  if (a - min(c.r, min(c.g, c.b)) < 0.078 && a < u.nklip.y) { return vec3<f32>(u.nklip.y); }
  return c;
}
struct VO { @builtin(position) pos: vec4<f32>, @location(0) wp: vec3<f32>, @location(1) col: vec4<f32> };
@vertex fn vs(@location(0) p: vec3<f32>, @location(1) c: vec4<f32>) -> VO {
  var o: VO; o.pos = u.vp * vec4<f32>(p, 1.0); o.wp = p; o.col = c; return o;
}
fn terang(wp: vec3<f32>) -> f32 {
  // normal datar dari turunan posisi (setara flatShading three.js), dua sisi
  var n = normalize(cross(dpdx(wp), dpdy(wp)));
  let v = normalize(u.eye.xyz - wp);
  if (dot(n, v) < 0.0) { n = -n; }
  return 0.42 + 0.45 * max(dot(n, normalize(u.light.xyz)), 0.0) + 0.22 * max(dot(n, v), 0.0);
}
@fragment fn fs_tri(i: VO) -> @location(0) vec4<f32> {
  if (potong(i.wp)) { discard; }
  return vec4<f32>(min(angkat(i.col.rgb) * terang(i.wp), vec3<f32>(1.0)), i.col.a);
}
@fragment fn fs_garis(i: VO) -> @location(0) vec4<f32> { if (potong(i.wp)) { discard; } return vec4<f32>(angkat(i.col.rgb), i.col.a); }

// ---- tekstur (ortofoto)
@group(1) @binding(0) var tx: texture_2d<f32>;
@group(1) @binding(1) var sm: sampler;
struct VT { @builtin(position) pos: vec4<f32>, @location(0) wp: vec3<f32>, @location(1) uv: vec2<f32>, @location(2) op: f32, @location(3) sh: f32 };
@vertex fn vs_tex(@location(0) p: vec3<f32>, @location(1) uv: vec2<f32>, @location(2) op: f32, @location(3) sh: f32) -> VT {
  var o: VT; o.pos = u.vp * vec4<f32>(p, 1.0); o.wp = p; o.uv = uv; o.op = op; o.sh = sh; return o;
}
@fragment fn fs_tex(i: VT) -> @location(0) vec4<f32> {
  let c = textureSample(tx, sm, i.uv);
  if (c.a * i.op < 0.02 || potong(i.wp)) { discard; }
  let d = terang(i.wp);
  let k = select(1.0, d, i.sh > 0.5);
  return vec4<f32>(min(c.rgb * k, vec3<f32>(1.0)), c.a * i.op);
}

// ---- titik layar (billboard), ukuran dalam piksel logis
struct VP { @builtin(position) pos: vec4<f32>, @location(0) q: vec2<f32>, @location(1) col: vec4<f32>, @location(2) gaya: f32, @location(3) wp: vec3<f32> };
@vertex fn vs_titik(@builtin(vertex_index) vi: u32, @location(0) p: vec3<f32>, @location(1) c: vec4<f32>, @location(2) uk: f32, @location(3) gaya: f32) -> VP {
  var sudut = array<vec2<f32>, 6>(vec2(-1.0,-1.0), vec2(1.0,-1.0), vec2(1.0,1.0), vec2(-1.0,-1.0), vec2(1.0,1.0), vec2(-1.0,1.0));
  let q = sudut[vi];
  var o: VP;
  var cp = u.vp * vec4<f32>(p, 1.0);
  cp = vec4<f32>(cp.xy + q * uk * 0.5 * u.layar.z * 2.0 / u.layar.xy * cp.w, cp.z, cp.w);
  o.pos = cp; o.q = q; o.col = c; o.gaya = gaya; o.wp = p; return o;
}
@fragment fn fs_titik(i: VP) -> @location(0) vec4<f32> {
  let r = length(i.q);
  if (r > 1.0 || potong(i.wp)) { discard; }
  if (i.gaya > 0.5 && r > 0.74) { return vec4<f32>(0.13, 0.13, 0.13, i.col.a); }
  return vec4<f32>(angkat(i.col.rgb), i.col.a);
}
"#;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniform {
    vp: [[f32; 4]; 4],
    eye: [f32; 4],
    light: [f32; 4],
    layar: [f32; 4],
    klip: [[f32; 4]; 4],
    nklip: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct VertexUv {
    pos: [f32; 3],
    uv: [f32; 2],
    op: f32,
    sh: f32,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct VertexTitik {
    pos: [f32; 3],
    col: [f32; 4],
    uk: f32,
    gaya: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Jenis {
    Tri { datar: bool },
    Garis,
    Titik,
    Tex,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct KunciPipa {
    jenis: Jenis,
    transparan: bool,
    bias: bool,
}

pub struct GpuMesh {
    vbuf: wgpu::Buffer,
    ibuf: Option<wgpu::Buffer>,
    n: u32,
    kunci: KunciPipa,
    tekstur: Option<wgpu::BindGroup>,
    pub topo: Topologi,
    pub transparan: bool,
    pub pusat: glam::Vec3,
}

pub struct Renderer {
    pipa: std::collections::HashMap<KunciPipa, wgpu::RenderPipeline>,
    bgl_tex: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    ubuf: wgpu::Buffer,
    bind: wgpu::BindGroup,
    ukuran: (u32, u32),
    msaa: Option<wgpu::TextureView>,
    depth: Option<wgpu::TextureView>,
    pub hasil: Option<wgpu::Texture>,
    pub hasil_view: Option<wgpu::TextureView>,
    /// warna latar RGBA (alpha 0 = transparan, dikomposit egui di atas gradien)
    pub latar: [f64; 4],
    /// terang minimum warna netral di tema gelap (0 = warna asli)
    pub angkat: f32,
    /// piksel per titik logis (untuk ukuran titik)
    pub ppp: f32,
    pub maks_tekstur: u32,
    /// bidang potong (n.x, n.y, n.z, d) di koordinat lokal: fragmen dengan n·p + d < 0 dibuang (maks. 4)
    pub klip: Vec<[f32; 4]>,
}

impl Renderer {
    pub fn new(device: &wgpu::Device) -> Self {
        let modul = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("ow3d"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let ubuf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ow3d-u"),
            size: std::mem::size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            }],
        });
        let bgl_tex = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("tex"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
            ],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            anisotropy_clamp: 8,
            ..Default::default()
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: ubuf.as_entire_binding() }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&bgl)], immediate_size: 0 });
        let layout_tex = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&bgl), Some(&bgl_tex)], immediate_size: 0 });
        let a_v = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4];
        let a_uv = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Float32, 3 => Float32];
        let a_t = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4, 2 => Float32, 3 => Float32];
        let mut pipa = std::collections::HashMap::new();
        let mut buat = |k: KunciPipa| {
            let (vs, fs, stride, attrs, step, topo, lay): (&str, &str, usize, &[wgpu::VertexAttribute], _, _, _) = match k.jenis {
                Jenis::Tri { datar } => ("vs", if datar { "fs_garis" } else { "fs_tri" }, std::mem::size_of::<Vertex>(), &a_v, wgpu::VertexStepMode::Vertex, wgpu::PrimitiveTopology::TriangleList, &layout),
                Jenis::Garis => ("vs", "fs_garis", std::mem::size_of::<Vertex>(), &a_v, wgpu::VertexStepMode::Vertex, wgpu::PrimitiveTopology::LineList, &layout),
                Jenis::Titik => ("vs_titik", "fs_titik", std::mem::size_of::<VertexTitik>(), &a_t, wgpu::VertexStepMode::Instance, wgpu::PrimitiveTopology::TriangleList, &layout),
                Jenis::Tex => ("vs_tex", "fs_tex", std::mem::size_of::<VertexUv>(), &a_uv, wgpu::VertexStepMode::Vertex, wgpu::PrimitiveTopology::TriangleList, &layout_tex),
            };
            let vb = [Some(wgpu::VertexBufferLayout { array_stride: stride as u64, step_mode: step, attributes: attrs })];
            let p = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(fs),
                layout: Some(lay),
                vertex: wgpu::VertexState { module: &modul, entry_point: Some(vs), compilation_options: Default::default(), buffers: &vb },
                primitive: wgpu::PrimitiveState { topology: topo, cull_mode: None, ..Default::default() },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(!k.transparan),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias: if k.bias { wgpu::DepthBiasState { constant: -4, slope_scale: -2.0, clamp: 0.0 } } else { Default::default() },
                }),
                multisample: wgpu::MultisampleState { count: SAMPEL, ..Default::default() },
                fragment: Some(wgpu::FragmentState {
                    module: &modul,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: FORMAT,
                        blend: Some(wgpu::BlendState {
                            color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::SrcAlpha, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add },
                            alpha: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add },
                        }),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            });
            pipa.insert(k, p);
        };
        for tr in [false, true] {
            for bias in [false, true] {
                for j in [Jenis::Tri { datar: false }, Jenis::Tri { datar: true }, Jenis::Tex] {
                    buat(KunciPipa { jenis: j, transparan: tr, bias });
                }
            }
            buat(KunciPipa { jenis: Jenis::Titik, transparan: tr, bias: false });
        }
        buat(KunciPipa { jenis: Jenis::Garis, transparan: false, bias: false });
        let maks_tekstur = device.limits().max_texture_dimension_2d;
        Renderer {
            pipa,
            bgl_tex,
            sampler,
            ubuf,
            bind,
            ukuran: (0, 0),
            msaa: None,
            depth: None,
            hasil: None,
            hasil_view: None,
            latar: [0.865, 0.88, 0.895, 1.0],
            angkat: 0.0,
            ppp: 1.0,
            maks_tekstur,
            klip: Vec::new(),
        }
    }

    /// Unggah gambar (beserta mipmap) sebagai tekstur, kembalikan bind group-nya.
    pub fn unggah_tekstur(&self, device: &wgpu::Device, queue: &wgpu::Queue, g: &Gambar) -> wgpu::BindGroup {
        let (w, h, _) = &g.mips[0];
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("orto"),
            size: wgpu::Extent3d { width: *w, height: *h, depth_or_array_layers: 1 },
            mip_level_count: g.mips.len() as u32,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (lv, (w, h, data)) in g.mips.iter().enumerate() {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo { texture: &tex, mip_level: lv as u32, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                data,
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(*h) },
                wgpu::Extent3d { width: *w, height: *h, depth_or_array_layers: 1 },
            );
        }
        let view = tex.create_view(&Default::default());
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("orto"),
            layout: &self.bgl_tex,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) }],
        })
    }

    pub fn unggah(&self, device: &wgpu::Device, m: &MeshCpu, tekstur: Option<&wgpu::BindGroup>) -> GpuMesh {
        let init = |isi: &[u8], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: isi, usage });
        let pusat = (glam::Vec3::from(m.min) + glam::Vec3::from(m.max)) * 0.5;
        let (jenis, vbuf, ibuf, n) = match m.topo {
            Topologi::Titik => {
                let v: Vec<VertexTitik> = m.v.iter().map(|q| VertexTitik { pos: q.pos, col: q.col, uk: m.ukuran_titik, gaya: m.gaya_titik }).collect();
                (Jenis::Titik, init(bytemuck::cast_slice(&v), wgpu::BufferUsages::VERTEX), None, v.len() as u32)
            }
            _ if !m.uv.is_empty() && tekstur.is_some() => {
                let v: Vec<VertexUv> = m.v.iter().zip(&m.uv).map(|(q, uv)| VertexUv { pos: q.pos, uv: *uv, op: q.col[3], sh: if m.datar { 0.0 } else { 1.0 } }).collect();
                (Jenis::Tex, init(bytemuck::cast_slice(&v), wgpu::BufferUsages::VERTEX), Some(init(bytemuck::cast_slice(&m.i), wgpu::BufferUsages::INDEX)), m.i.len() as u32)
            }
            t => (
                if t == Topologi::Garis { Jenis::Garis } else { Jenis::Tri { datar: m.datar } },
                init(bytemuck::cast_slice(&m.v), wgpu::BufferUsages::VERTEX),
                Some(init(bytemuck::cast_slice(&m.i), wgpu::BufferUsages::INDEX)),
                m.i.len() as u32,
            ),
        };
        let transparan = m.transparan && jenis != Jenis::Garis;
        GpuMesh {
            vbuf,
            ibuf,
            n,
            kunci: KunciPipa { jenis, transparan, bias: m.bias && jenis != Jenis::Garis && jenis != Jenis::Titik },
            tekstur: tekstur.cloned().filter(|_| jenis == Jenis::Tex),
            topo: m.topo,
            transparan,
            pusat,
        }
    }

    /// Siapkan tekstur untuk ukuran ini; true bila tekstur hasil dibuat ulang.
    pub fn atur_ukuran(&mut self, device: &wgpu::Device, w: u32, h: u32) -> bool {
        let (w, h) = (w.max(1), h.max(1));
        if self.ukuran == (w, h) && self.hasil.is_some() {
            return false;
        }
        self.ukuran = (w, h);
        let tex = |label, format, sampel, usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: sampel,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
            })
        };
        self.msaa = Some(tex("ow3d-msaa", FORMAT, SAMPEL, wgpu::TextureUsages::RENDER_ATTACHMENT).create_view(&Default::default()));
        self.depth = Some(tex("ow3d-depth", DEPTH, SAMPEL, wgpu::TextureUsages::RENDER_ATTACHMENT).create_view(&Default::default()));
        let hasil = tex(
            "ow3d-hasil",
            FORMAT,
            1,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC,
        );
        self.hasil_view = Some(hasil.create_view(&Default::default()));
        self.hasil = Some(hasil);
        true
    }

    pub fn ukuran(&self) -> (u32, u32) {
        self.ukuran
    }

    /// Gambar mesh: opak, garis, titik, lalu transparan (jauh -> dekat).
    pub fn gambar(&self, device: &wgpu::Device, queue: &wgpu::Queue, kam: &Kamera, jangkau: f32, mesh: &[&GpuMesh]) {
        let (Some(msaa), Some(depth), Some(hasil)) = (&self.msaa, &self.depth, &self.hasil_view) else { return };
        let (w, h) = self.ukuran;
        let mata = kam.mata_data();
        let cahaya = (-kam.arah() + glam::Vec3::new(-0.3, 0.4, 1.2)).normalize();
        let u = Uniform {
            vp: kam.view_proj(w as f32 / h as f32, jangkau).to_cols_array_2d(),
            eye: [mata.x, mata.y, mata.z, 1.0],
            light: [cahaya.x, cahaya.y, cahaya.z, 0.0],
            layar: [w as f32, h as f32, self.ppp, 0.0],
            klip: {
                let mut k = [[0.0f32; 4]; 4];
                for (i, b) in self.klip.iter().take(4).enumerate() {
                    k[i] = *b;
                }
                k
            },
            nklip: [self.klip.len().min(4) as f32, self.angkat, 0.0, 0.0],
        };
        queue.write_buffer(&self.ubuf, 0, bytemuck::bytes_of(&u));
        let mut enc = device.create_command_encoder(&Default::default());
        {
            let [r, g, b, a] = self.latar;
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ow3d"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: msaa,
                    depth_slice: None,
                    resolve_target: Some(hasil),
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a }), store: wgpu::StoreOp::Discard },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            rp.set_bind_group(0, &self.bind, &[]);
            let urutan = |m: &GpuMesh| match (m.kunci.transparan, m.kunci.jenis) {
                (false, Jenis::Garis) => 1,
                (false, _) => 0,
                (true, Jenis::Titik) => 2,
                (true, _) => 3,
            };
            let mut daftar: Vec<&&GpuMesh> = mesh.iter().filter(|m| m.n > 0).collect();
            daftar.sort_by(|a, b| urutan(a).cmp(&urutan(b)).then_with(|| if urutan(a) == 3 { b.pusat.distance(mata).total_cmp(&a.pusat.distance(mata)) } else { std::cmp::Ordering::Equal }));
            for m in daftar {
                let Some(p) = self.pipa.get(&m.kunci) else { continue };
                rp.set_pipeline(p);
                if let Some(t) = &m.tekstur {
                    rp.set_bind_group(1, t, &[]);
                }
                rp.set_vertex_buffer(0, m.vbuf.slice(..));
                match &m.ibuf {
                    Some(ib) => {
                        rp.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
                        rp.draw_indexed(0..m.n, 0, 0..1);
                    }
                    None => rp.draw(0..6, 0..m.n),
                }
            }
        }
        queue.submit([enc.finish()]);
    }

    /// Baca tekstur hasil ke RGBA8 (untuk PNG / uji).
    pub fn baca(&self, device: &wgpu::Device, queue: &wgpu::Queue) -> Option<(u32, u32, Vec<u8>)> {
        let tex = self.hasil.as_ref()?;
        let (w, h) = self.ukuran;
        let baris = (w * 4).div_ceil(256) * 256;
        let buf = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (baris * h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut enc = device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(baris), rows_per_image: Some(h) } },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        queue.submit([enc.finish()]);
        let (tx, rx) = std::sync::mpsc::channel();
        buf.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        device.poll(wgpu::PollType::wait_indefinitely()).ok()?;
        rx.recv().ok()?.ok()?;
        let data = buf.slice(..).get_mapped_range().ok()?;
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            let a = (y * baris) as usize;
            out.extend_from_slice(&data[a..a + (w * 4) as usize]);
        }
        Some((w, h, out))
    }
}
