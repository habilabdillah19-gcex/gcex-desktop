//! Renderer wgpu di dalam panel egui: kotak blok (instansi), segitiga dan garis berwarna. Dipakai tampilan 3D dan penampang 2D.
use eframe::egui;
use eframe::egui_wgpu::{self, wgpu};
use glam::Mat4;
use std::sync::Arc;

/// sampel antialias; sama untuk `NativeOptions::multisampling` dan semua pipeline
pub const MSAA: u32 = 4;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

const SHADER: &str = r#"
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
// garis sedikit di depan permukaan yang ditempelinya
@vertex fn vs_garis(@location(0) pos: vec3<f32>, @location(1) col: vec4<f32>) -> V {
  var o: V;
  o.p = u.mvp * vec4<f32>(pos, 1.0);
  o.p.z = o.p.z - 0.0005 * o.p.w;
  o.c = col;
  return o;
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

struct Gpu {
    padat: wgpu::RenderPipeline,
    dalam: wgpu::RenderPipeline,
    campur: wgpu::RenderPipeline,
    garis: wgpu::RenderPipeline,
    isi: wgpu::RenderPipeline,
    ubuf: wgpu::Buffer,
    bg: wgpu::BindGroup,
    kotak: Option<wgpu::Buffer>,
    n_kotak: u32,
    versi: u64,
    titik: Option<wgpu::Buffer>,
}

pub fn pasang(rs: &egui_wgpu::RenderState) {
    let dev = &rs.device;
    let sm = dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("blok"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
    let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        }],
    });
    let pl = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&bgl)], immediate_size: 0 });
    let atr_k = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Unorm8x4];
    let atr_t = wgpu::vertex_attr_array![0 => Float32x3, 1 => Unorm8x4];
    use wgpu::{CompareFunction as C, PrimitiveTopology as P};
    let buat = |vs: &str, topology: P, tulis_dalam: bool, banding: C, warna: bool| {
        let kotak = vs == "vs_kotak";
        let (stride, step_mode, attributes): (_, _, &[wgpu::VertexAttribute]) = if kotak { (28, wgpu::VertexStepMode::Instance, &atr_k) } else { (16, wgpu::VertexStepMode::Vertex, &atr_t) };
        dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(vs),
            layout: Some(&pl),
            vertex: wgpu::VertexState { module: &sm, entry_point: Some(vs), compilation_options: Default::default(), buffers: &[Some(wgpu::VertexBufferLayout { array_stride: stride, step_mode, attributes })] },
            primitive: wgpu::PrimitiveState { topology, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState { format: DEPTH, depth_write_enabled: Some(tulis_dalam), depth_compare: Some(banding), stencil: Default::default(), bias: Default::default() }),
            multisample: wgpu::MultisampleState { count: MSAA, ..Default::default() },
            fragment: Some(wgpu::FragmentState {
                module: &sm,
                entry_point: Some("fs"),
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
    let ubuf = dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: 112, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    let bg = dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &bgl, entries: &[wgpu::BindGroupEntry { binding: 0, resource: ubuf.as_entire_binding() }] });
    let g = Gpu {
        padat: buat("vs_kotak", P::TriangleList, true, C::Less, true),
        dalam: buat("vs_kotak", P::TriangleList, true, C::Less, false),
        campur: buat("vs_kotak", P::TriangleList, false, C::LessEqual, true),
        garis: buat("vs_garis", P::LineList, true, C::Less, true),
        isi: buat("vs_isi", P::TriangleList, false, C::Less, true),
        ubuf,
        bg,
        kotak: None,
        n_kotak: 0,
        versi: 0,
        titik: None,
    };
    rs.renderer.write().callback_resources.insert(g);
}

/// Satu frame. Kotak hanya diunggah bila `versi` berubah; garis dan segitiga (sedikit) setiap frame.
pub struct Gambar {
    pub mvp: Mat4,
    pub sumbu: [f32; 4],
    pub cahaya: bool,
    pub op: f32,
    pub kotak: Arc<Vec<Kotak>>,
    pub versi: u64,
    pub garis: Vec<Titik>,
    pub segitiga: Vec<Titik>,
}

fn buf(dev: &wgpu::Device, q: &wgpu::Queue, isi: &[u8]) -> Option<wgpu::Buffer> {
    (!isi.is_empty()).then(|| {
        let b = dev.create_buffer(&wgpu::BufferDescriptor { label: Some("blok"), size: isi.len() as u64, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        q.write_buffer(&b, 0, isi);
        b
    })
}

/// Batas kotak yang muat di satu buffer (dibatasi kartu grafis; 256 MB dijamin wgpu).
pub const MAKS_KOTAK: usize = (256 << 20) / 28;

impl egui_wgpu::CallbackTrait for Gambar {
    fn prepare(&self, dev: &wgpu::Device, q: &wgpu::Queue, _: &egui_wgpu::ScreenDescriptor, _: &mut wgpu::CommandEncoder, res: &mut egui_wgpu::CallbackResources) -> Vec<wgpu::CommandBuffer> {
        let g: &mut Gpu = res.get_mut().expect("Gpu terpasang");
        if g.versi != self.versi {
            g.versi = self.versi;
            let k = &self.kotak[..self.kotak.len().min(MAKS_KOTAK)];
            g.n_kotak = k.len() as u32;
            g.kotak = buf(dev, q, bytemuck::cast_slice(k));
        }
        let mut t = self.segitiga.clone();
        t.extend(&self.garis);
        g.titik = buf(dev, q, bytemuck::cast_slice(&t));
        let mut u = [0f32; 28];
        u[..16].copy_from_slice(&self.mvp.to_cols_array());
        u[16..20].copy_from_slice(&self.sumbu);
        u[20..24].copy_from_slice(&[0.35, -0.45, 0.82, self.cahaya as u8 as f32]);
        u[24] = self.op;
        q.write_buffer(&g.ubuf, 0, bytemuck::cast_slice(&u));
        vec![]
    }

    fn paint(&self, info: egui::PaintCallbackInfo, rp: &mut wgpu::RenderPass<'static>, res: &egui_wgpu::CallbackResources) {
        let g: &Gpu = res.get().expect("Gpu terpasang");
        let v = info.viewport_in_pixels();
        if v.width_px <= 0 || v.height_px <= 0 {
            return;
        }
        rp.set_viewport(v.left_px as f32, v.top_px as f32, v.width_px as f32, v.height_px as f32, 0.0, 1.0);
        rp.set_bind_group(0, &g.bg, &[]);
        let kotak = |rp: &mut wgpu::RenderPass<'static>, p: &wgpu::RenderPipeline| {
            if let Some(b) = &g.kotak {
                rp.set_pipeline(p);
                rp.set_vertex_buffer(0, b.slice(..));
                rp.draw(0..36, 0..g.n_kotak);
            }
        };
        let (ns, ng) = (self.segitiga.len() as u32, self.garis.len() as u32);
        let titik = |rp: &mut wgpu::RenderPass<'static>, p: &wgpu::RenderPipeline, r: std::ops::Range<u32>| {
            if let Some(b) = g.titik.as_ref().filter(|_| !r.is_empty()) {
                rp.set_pipeline(p);
                rp.set_vertex_buffer(0, b.slice(..));
                rp.draw(r, 0..1);
            }
        };
        if self.op >= 1.0 {
            kotak(rp, &g.padat);
            titik(rp, &g.garis, ns..ns + ng);
        } else {
            titik(rp, &g.garis, ns..ns + ng);
            // agak tembus: kedalaman dulu, lalu hanya permukaan terdepan yang dicampur. Sangat tembus: semua lapisan terlihat
            if self.op >= 0.5 {
                kotak(rp, &g.dalam);
            }
            kotak(rp, &g.campur);
        }
        titik(rp, &g.isi, 0..ns);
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
    }
}
