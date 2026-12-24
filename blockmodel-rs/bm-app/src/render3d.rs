//! Renderer wgpu di dalam panel egui: kotak blok (instansi), segitiga dan garis berwarna. Dipakai tampilan 3D dan penampang 2D.
use eframe::egui;
use eframe::egui_wgpu::{self, wgpu};
use bm_core::orto::Orto;
use glam::Mat4;
use std::collections::HashMap;
use std::sync::Arc;

/// sampel antialias; sama untuk `NativeOptions::multisampling` dan semua pipeline
pub const MSAA: u32 = 4;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

const SHADER: &str = r#"
// op: x = opasitas; zw = ukuran layar (poin)
struct U { mvp: mat4x4<f32>, sumbu: vec4<f32>, cahaya: vec4<f32>, op: vec4<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct V { @invariant @builtin(position) p: vec4<f32>, @location(0) c: vec4<f32> };
// satu kotak per instansi: pusat, ukuran, warna. `sumbu` = arah sumbu x dan y model (block model terotasi)
@vertex fn vs_kotak(@builtin(vertex_index) i: u32, @location(0) pos: vec3<f32>, @location(1) uk: vec3<f32>, @location(2) col: vec4<f32>) -> V {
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
  let d = k * uk;
  let w = vec3(u.sumbu.xy * d.x + u.sumbu.zw * d.y, d.z);
  let nw = vec3(u.sumbu.xy * n.x + u.sumbu.zw * n.y, n.z);
  var o: V;
  o.p = u.mvp * vec4<f32>(pos + w, 1.0);
  // cahaya.w = 0: warna rata (penampang 2D, supaya warnanya sama dengan legenda)
  let l = mix(1.0, 0.62 + 0.38 * abs(dot(nw, normalize(u.cahaya.xyz))), u.cahaya.w);
  o.c = vec4<f32>(col.rgb * l, u.op.x);
  return o;
}
@vertex fn vs_isi(@location(0) pos: vec3<f32>, @location(1) col: vec4<f32>) -> V {
  var o: V;
  o.p = u.mvp * vec4<f32>(pos, 1.0);
  o.c = col;
  return o;
}
// permukaan berlapis: opasitasnya dari `u`, warnanya sudah memuat bayangan
@vertex fn vs_muka(@location(0) pos: vec3<f32>, @location(1) col: vec4<f32>) -> V {
  var o: V;
  o.p = u.mvp * vec4<f32>(pos, 1.0);
  o.c = vec4<f32>(col.rgb, u.op.x);
  return o;
}
// ruas garis setebal `tebal` poin, menghadap layar, sedikit di depan permukaan yang ditempelinya. Ruas sepanjang nol = titik persegi
@vertex fn vs_garis(@builtin(vertex_index) i: u32, @location(0) a: vec3<f32>, @location(1) b: vec3<f32>, @location(2) col: vec4<f32>, @location(3) tebal: f32) -> V {
  var p = u.mvp * vec4<f32>(a, 1.0);
  var q = u.mvp * vec4<f32>(b, 1.0);
  let e = 0.0001;
  var o: V;
  o.c = col;
  if p.w < e && q.w < e {
    o.p = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    return o;
  }
  if p.w < e { p = mix(p, q, (e - p.w) / (q.w - p.w)); } else if q.w < e { q = mix(q, p, (e - q.w) / (p.w - q.w)); }
  let s = u.op.zw * 0.5;
  var d = (q.xy / q.w - p.xy / p.w) * s;
  let l = length(d);
  let nol = l < 0.001;
  d = select(d / max(l, 0.001), vec2(1.0, 0.0), nol);
  var sudut = array<vec2<f32>, 6>(vec2(0.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(0.0, -1.0), vec2(1.0, 1.0), vec2(0.0, 1.0));
  let k = sudut[i];
  o.p = select(p, q, k.x > 0.5);
  let geser = vec2(-d.y, d.x) * k.y + d * (k.x * 2.0 - 1.0) * select(0.35, 1.0, nol);
  o.p.x += geser.x * tebal * 0.5 / s.x * o.p.w;
  o.p.y += geser.y * tebal * 0.5 / s.y * o.p.w;
  o.p.z = o.p.z - 0.0005 * o.p.w;
  return o;
}
struct T { @builtin(position) p: vec4<f32>, @location(0) uv: vec2<f32> };
@group(1) @binding(0) var gambar: texture_2d<f32>;
@group(1) @binding(1) var penyaring: sampler;
@vertex fn vs_tekstur(@location(0) pos: vec3<f32>, @location(1) uv: vec2<f32>) -> T {
  var o: T;
  o.p = u.mvp * vec4<f32>(pos, 1.0);
  o.uv = uv;
  return o;
}
@fragment fn fs_tekstur(i: T) -> @location(0) vec4<f32> {
  let c = textureSample(gambar, penyaring, i.uv);
  if any(i.uv < vec2(0.0)) || any(i.uv > vec2(1.0)) { discard; }
  return vec4<f32>(c.rgb * u.op.x, u.op.x);
}
@fragment fn fs(i: V) -> @location(0) vec4<f32> { return vec4<f32>(i.c.rgb * i.c.a, i.c.a); }
"#;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Kotak {
    pub pos: [f32; 3],
    pub ukuran: [f32; 3],
    pub warna: [u8; 4],
}
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Titik {
    pub pos: [f32; 3],
    pub warna: [u8; 4],
}

/// Satu ruas garis; `a == b` = titik persegi.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Ruas {
    pub a: [f32; 3],
    pub b: [f32; 3],
    pub warna: [u8; 4],
    pub tebal: f32,
}
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct TitikUv {
    pub pos: [f32; 3],
    pub uv: [f32; 2],
}

/// Isi lapisan yang hanya diunggah sekali ke kartu grafis. Posisi relatif terhadap `asal` (koordinat lokal).
#[derive(Default)]
pub struct Isi {
    pub asal: [f64; 3],
    pub segitiga: Vec<Titik>,
    pub tekstur: Option<(Arc<Orto>, Vec<TitikUv>)>,
}
#[derive(Clone)]
pub struct Lapis {
    pub versi: u64,
    pub isi: Arc<Isi>,
    pub op: f32,
    /// mvp yang sudah digeser ke `isi.asal`
    pub mvp: Mat4,
    /// digambar paling belakang, lepas dari kedalaman (latar plan 2D)
    pub latar: bool,
}
struct LapisGpu {
    ubuf: wgpu::Buffer,
    bg: wgpu::BindGroup,
    segitiga: Vec<(wgpu::Buffer, u32)>,
    tekstur: Option<(wgpu::BindGroup, wgpu::Buffer, u32)>,
}

struct Gpu {
    padat: wgpu::RenderPipeline,
    dalam: wgpu::RenderPipeline,
    campur: wgpu::RenderPipeline,
    garis: wgpu::RenderPipeline,
    /// garis penampang 2D: selalu di atas blok
    garis_atas: wgpu::RenderPipeline,
    isi: wgpu::RenderPipeline,
    muka_padat: wgpu::RenderPipeline,
    muka: wgpu::RenderPipeline,
    tek_padat: wgpu::RenderPipeline,
    tek: wgpu::RenderPipeline,
    tek_latar: wgpu::RenderPipeline,
    bgl: wgpu::BindGroupLayout,
    bgl_tek: wgpu::BindGroupLayout,
    penyaring: wgpu::Sampler,
    ubuf: wgpu::Buffer,
    bg: wgpu::BindGroup,
    kotak: Option<wgpu::Buffer>,
    n_kotak: u32,
    versi: u64,
    titik: Option<wgpu::Buffer>,
    ruas: Vec<(wgpu::Buffer, u32)>,
    lapis: HashMap<u64, LapisGpu>,
}

fn seragam(dev: &wgpu::Device, bgl: &wgpu::BindGroupLayout) -> (wgpu::Buffer, wgpu::BindGroup) {
    let b = dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: 112, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    let g = dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: bgl, entries: &[wgpu::BindGroupEntry { binding: 0, resource: b.as_entire_binding() }] });
    (b, g)
}

pub fn pasang(rs: &egui_wgpu::RenderState) {
    let dev = &rs.device;
    let sm = dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("blok"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
    let tata = |entries: &[wgpu::BindGroupLayoutEntry]| dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries });
    let butir = |binding, visibility, ty| wgpu::BindGroupLayoutEntry { binding, visibility, ty, count: None };
    let bgl = tata(&[butir(0, wgpu::ShaderStages::VERTEX_FRAGMENT, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None })]);
    let bgl_tek = tata(&[
        butir(0, wgpu::ShaderStages::FRAGMENT, wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }),
        butir(1, wgpu::ShaderStages::FRAGMENT, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
    ]);
    let susun = |l: &[Option<&wgpu::BindGroupLayout>]| dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: l, immediate_size: 0 });
    let (pl, pl_tek) = (susun(&[Some(&bgl)]), susun(&[Some(&bgl), Some(&bgl_tek)]));
    let atr_k = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Unorm8x4];
    let atr_t = wgpu::vertex_attr_array![0 => Float32x3, 1 => Unorm8x4];
    let atr_r = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Unorm8x4, 3 => Float32];
    let atr_u = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2];
    use wgpu::CompareFunction as C;
    use wgpu::VertexStepMode as S;
    let buat = |vs: &str, tulis_dalam: bool, banding: C, warna: bool| {
        let (stride, step_mode, attributes): (_, _, &[wgpu::VertexAttribute]) = match vs {
            "vs_kotak" => (28, S::Instance, &atr_k),
            "vs_garis" => (32, S::Instance, &atr_r),
            "vs_tekstur" => (20, S::Vertex, &atr_u),
            _ => (16, S::Vertex, &atr_t),
        };
        let tek = vs == "vs_tekstur";
        dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(vs),
            layout: Some(if tek { &pl_tek } else { &pl }),
            vertex: wgpu::VertexState { module: &sm, entry_point: Some(vs), compilation_options: Default::default(), buffers: &[Some(wgpu::VertexBufferLayout { array_stride: stride, step_mode, attributes })] },
            primitive: Default::default(),
            depth_stencil: Some(wgpu::DepthStencilState { format: DEPTH, depth_write_enabled: Some(tulis_dalam), depth_compare: Some(banding), stencil: Default::default(), bias: Default::default() }),
            multisample: wgpu::MultisampleState { count: MSAA, ..Default::default() },
            fragment: Some(wgpu::FragmentState {
                module: &sm,
                entry_point: Some(if tek { "fs_tekstur" } else { "fs" }),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: rs.target_format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: if warna { wgpu::ColorWrites::ALL } else { wgpu::ColorWrites::empty() },
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    };
    let (ubuf, bg) = seragam(dev, &bgl);
    let g = Gpu {
        padat: buat("vs_kotak", true, C::Less, true),
        dalam: buat("vs_kotak", true, C::Less, false),
        campur: buat("vs_kotak", false, C::LessEqual, true),
        garis: buat("vs_garis", true, C::LessEqual, true),
        garis_atas: buat("vs_garis", false, C::Always, true),
        isi: buat("vs_isi", false, C::Less, true),
        muka_padat: buat("vs_muka", true, C::Less, true),
        muka: buat("vs_muka", false, C::Less, true),
        tek_padat: buat("vs_tekstur", true, C::Less, true),
        tek: buat("vs_tekstur", false, C::Less, true),
        tek_latar: buat("vs_tekstur", false, C::Always, true),
        penyaring: dev.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, mipmap_filter: wgpu::MipmapFilterMode::Linear, ..Default::default() }),
        bgl,
        bgl_tek,
        ubuf,
        bg,
        kotak: None,
        n_kotak: 0,
        versi: 0,
        titik: None,
        ruas: vec![],
        lapis: HashMap::new(),
    };
    rs.renderer.write().callback_resources.insert(g);
}

/// Satu frame. Kotak dan lapisan hanya diunggah bila `versi` baru; ruas dan segitiga (sedikit) setiap frame.
pub struct Gambar {
    pub mvp: Mat4,
    pub sumbu: [f32; 4],
    pub cahaya: bool,
    pub dua_d: bool,
    pub op: f32,
    /// ukuran layar dalam poin
    pub layar: [f32; 2],
    pub kotak: Arc<Vec<Kotak>>,
    pub versi: u64,
    pub ruas: Vec<Ruas>,
    pub segitiga: Vec<Titik>,
    pub lapis: Vec<Lapis>,
}

fn buf(dev: &wgpu::Device, q: &wgpu::Queue, isi: &[u8]) -> Option<wgpu::Buffer> {
    (!isi.is_empty()).then(|| {
        let b = dev.create_buffer(&wgpu::BufferDescriptor { label: Some("blok"), size: isi.len() as u64, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        q.write_buffer(&b, 0, isi);
        b
    })
}

/// Batas satu buffer (dibatasi kartu grafis; 256 MB dijamin wgpu).
const MAKS_BUFFER: usize = 256 << 20;
/// Batas kotak yang muat di satu buffer.
pub const MAKS_KOTAK: usize = MAKS_BUFFER / 28;

/// Gambar yang diperkecil separuh, untuk mipmap.
fn separuh(px: &[u8], w: usize, h: usize) -> (Vec<u8>, usize, usize) {
    let (w2, h2) = ((w / 2).max(1), (h / 2).max(1));
    let mut o = Vec::with_capacity(w2 * h2 * 4);
    for y in 0..h2 {
        for x in 0..w2 {
            for c in 0..4 {
                let v = |dx: usize, dy: usize| px[((2 * y + dy).min(h - 1) * w + (2 * x + dx).min(w - 1)) * 4 + c] as u32;
                o.push(((v(0, 0) + v(1, 0) + v(0, 1) + v(1, 1) + 2) / 4) as u8);
            }
        }
    }
    (o, w2, h2)
}
/// RGB → RGBA, dan sisi yang melebihi batas kartu grafis diperkecil.
fn rgba(o: &Orto, maks: usize) -> (Vec<u8>, usize, usize) {
    let n = o.w.max(o.h).div_ceil(maks);
    let (w, h) = (o.w.div_ceil(n), o.h.div_ceil(n));
    let px = (0..h).flat_map(|y| (0..w).map(move |x| (y * n * o.w + x * n) * 3)).flat_map(|i| [o.px[i], o.px[i + 1], o.px[i + 2], 255]).collect();
    (px, w, h)
}

impl Gpu {
    fn tekstur(&self, dev: &wgpu::Device, q: &wgpu::Queue, o: &Orto) -> wgpu::BindGroup {
        let (mut px, mut w, mut h) = rgba(o, dev.limits().max_texture_dimension_2d as usize);
        let tingkat = w.max(h).ilog2() + 1;
        let t = dev.create_texture(&wgpu::TextureDescriptor {
            label: Some("ortofoto"),
            size: wgpu::Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 },
            mip_level_count: tingkat,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for k in 0..tingkat {
            q.write_texture(
                wgpu::TexelCopyTextureInfo { texture: &t, mip_level: k, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                &px,
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * w as u32), rows_per_image: None },
                wgpu::Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 },
            );
            (px, w, h) = separuh(&px, w, h);
        }
        let v = t.create_view(&Default::default());
        dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.bgl_tek,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&v) }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.penyaring) }],
        })
    }
}

impl Gambar {
    fn seragam(&self, mvp: &Mat4, op: f32) -> [f32; 28] {
        let mut u = [0f32; 28];
        u[..16].copy_from_slice(&mvp.to_cols_array());
        u[16..20].copy_from_slice(&self.sumbu);
        u[20..24].copy_from_slice(&[0.35, -0.45, 0.82, self.cahaya as u8 as f32]);
        u[24..].copy_from_slice(&[op, 0.0, self.layar[0], self.layar[1]]);
        u
    }
}

impl egui_wgpu::CallbackTrait for Gambar {
    fn prepare(&self, dev: &wgpu::Device, q: &wgpu::Queue, _: &egui_wgpu::ScreenDescriptor, _: &mut wgpu::CommandEncoder, res: &mut egui_wgpu::CallbackResources) -> Vec<wgpu::CommandBuffer> {
        let g: &mut Gpu = res.get_mut().expect("Gpu terpasang");
        if g.versi != self.versi {
            g.versi = self.versi;
            let k = &self.kotak[..self.kotak.len().min(MAKS_KOTAK)];
            g.n_kotak = k.len() as u32;
            g.kotak = buf(dev, q, bytemuck::cast_slice(k));
        }
        g.titik = buf(dev, q, bytemuck::cast_slice(&self.segitiga));
        let pecah = |isi: &[u8], tiap: usize| isi.chunks((MAKS_BUFFER / tiap / 3 * 3) * tiap).filter_map(|c| Some((buf(dev, q, c)?, (c.len() / tiap) as u32))).collect::<Vec<_>>();
        g.ruas = pecah(bytemuck::cast_slice(&self.ruas), 32);
        q.write_buffer(&g.ubuf, 0, bytemuck::cast_slice(&self.seragam(&self.mvp, self.op)));
        g.lapis.retain(|k, _| self.lapis.iter().any(|l| l.versi == *k));
        for l in &self.lapis {
            if !g.lapis.contains_key(&l.versi) {
                let (ubuf, bg) = seragam(dev, &g.bgl);
                let tekstur = l.isi.tekstur.as_ref().and_then(|(o, t)| Some((g.tekstur(dev, q, o), buf(dev, q, bytemuck::cast_slice(&t[..t.len().min(MAKS_BUFFER / 20 / 3 * 3)]))?, t.len() as u32)));
                g.lapis.insert(l.versi, LapisGpu { ubuf, bg, segitiga: pecah(bytemuck::cast_slice(&l.isi.segitiga), 16), tekstur });
            }
            q.write_buffer(&g.lapis[&l.versi].ubuf, 0, bytemuck::cast_slice(&self.seragam(&l.mvp, l.op)));
        }
        vec![]
    }

    fn paint(&self, info: egui::PaintCallbackInfo, rp: &mut wgpu::RenderPass<'static>, res: &egui_wgpu::CallbackResources) {
        let g: &Gpu = res.get().expect("Gpu terpasang");
        let v = info.viewport_in_pixels();
        if v.width_px <= 0 || v.height_px <= 0 {
            return;
        }
        rp.set_viewport(v.left_px as f32, v.top_px as f32, v.width_px as f32, v.height_px as f32, 0.0, 1.0);
        let lapis = |rp: &mut wgpu::RenderPass<'static>, pilih: &dyn Fn(&Lapis) -> bool, muka: &wgpu::RenderPipeline, tek: &wgpu::RenderPipeline| {
            for l in self.lapis.iter().filter(|l| pilih(l)) {
                let Some(k) = g.lapis.get(&l.versi) else { continue };
                rp.set_bind_group(0, &k.bg, &[]);
                for (b, n) in &k.segitiga {
                    rp.set_pipeline(muka);
                    rp.set_vertex_buffer(0, b.slice(..));
                    rp.draw(0..*n, 0..1);
                }
                if let Some((bg, b, n)) = &k.tekstur {
                    rp.set_pipeline(tek);
                    rp.set_bind_group(1, bg, &[]);
                    rp.set_vertex_buffer(0, b.slice(..));
                    rp.draw(0..*n, 0..1);
                }
            }
            rp.set_bind_group(0, &g.bg, &[]);
        };
        let kotak = |rp: &mut wgpu::RenderPass<'static>, p: &wgpu::RenderPipeline| {
            if let Some(b) = &g.kotak {
                rp.set_pipeline(p);
                rp.set_vertex_buffer(0, b.slice(..));
                rp.draw(0..36, 0..g.n_kotak);
            }
        };
        let garis = |rp: &mut wgpu::RenderPass<'static>, p: &wgpu::RenderPipeline| {
            for (b, n) in &g.ruas {
                rp.set_pipeline(p);
                rp.set_vertex_buffer(0, b.slice(..));
                rp.draw(0..6, 0..*n);
            }
        };
        rp.set_bind_group(0, &g.bg, &[]);
        lapis(rp, &|l| l.latar, &g.muka, &g.tek_latar);
        if self.op >= 1.0 {
            kotak(rp, &g.padat);
        }
        lapis(rp, &|l| !l.latar && l.op >= 1.0, &g.muka_padat, &g.tek_padat);
        if !self.dua_d {
            garis(rp, &g.garis);
        }
        if self.op < 1.0 {
            // agak tembus: kedalaman dulu, lalu hanya permukaan terdepan yang dicampur. Sangat tembus: semua lapisan terlihat
            if self.op >= 0.5 {
                kotak(rp, &g.dalam);
            }
            kotak(rp, &g.campur);
        }
        lapis(rp, &|l| !l.latar && l.op < 1.0, &g.muka, &g.tek);
        if self.dua_d {
            garis(rp, &g.garis_atas);
        }
        if let Some(b) = &g.titik {
            rp.set_pipeline(&g.isi);
            rp.set_vertex_buffer(0, b.slice(..));
            rp.draw(0..self.segitiga.len() as u32, 0..1);
        }
    }
}

#[cfg(test)]
mod uji {
    /// Shader dikompilasi saat jendela dibuka; galatnya menutup aplikasi, jadi diperiksa di sini tanpa kartu grafis.
    #[test]
    fn shader_sah() {
        use super::wgpu::naga::{front::wgsl, valid};
        let m = wgsl::parse_str(super::SHADER).unwrap_or_else(|e| panic!("{}", e.emit_to_string(super::SHADER)));
        valid::Validator::new(valid::ValidationFlags::all(), valid::Capabilities::empty()).validate(&m).unwrap();
        assert_eq!(std::mem::size_of::<super::Kotak>(), 28);
        assert_eq!(std::mem::size_of::<super::Titik>(), 16);
        assert_eq!(std::mem::size_of::<super::Ruas>(), 32);
        assert_eq!(std::mem::size_of::<super::TitikUv>(), 20);
    }

    #[test]
    fn tekstur_ortofoto() {
        let o = super::Orto { nama: String::new(), w: 5, h: 3, e0: 0.0, n0: 0.0, dx: 1.0, dy: 1.0, px: (0..45).collect(), info: String::new() };
        let (px, w, h) = super::rgba(&o, 4);
        assert_eq!((w, h, &px[..8]), (3, 2, &[0, 1, 2, 255, 6, 7, 8, 255][..]));
        let (px, w, h) = super::separuh(&[10, 0, 0, 255, 20, 0, 0, 255, 30, 0, 0, 255, 40, 0, 0, 255], 2, 2);
        assert_eq!((px, w, h), (vec![25, 0, 0, 255], 1, 1));
    }
}
