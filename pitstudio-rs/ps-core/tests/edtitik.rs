//! Edit titik → Perbarui permukaan (`pit_final::dari_string`): string pit yang tidak diubah memberi tapak & volume sama
//! dengan *Buat pit*; menggeser cincin crest keluar menambah volume, ke dalam menguranginya.
mod umum;
use serde_json::Value;

#[test]
fn perbarui_tanpa_ubah_sama_dengan_buat_pit() {
    let mut pj = umum::json("proyek/k.pit.json");
    pj["rOn"] = Value::Bool(false);
    let p = ps_core::pit_final::buat(&pj).expect("buat pit");
    let l: Vec<Vec<[f64; 3]>> = p.hasil.s.iter().map(|q| q.pts.clone()).collect();
    let ts = |l: &[Vec<[f64; 3]>]| -> Vec<(String, Vec<[f64; 3]>)> { p.hasil.s.iter().zip(l).map(|(q, x)| (q.t.clone(), x.clone())).collect() };
    let q = ps_core::pit_final::dari_string(&pj, &ts(&l)).expect("dari_string");
    let (a, b) = (p.vol.tot, q.vol.tot);
    assert!((a - b).abs() <= 0.005 * a, "volume Buat pit {a} vs Perbarui {b}");
    // string tertutup di RL tengah: seluruh cincin digeser 20 m menjauhi pusat → volume naik
    let mut tt: Vec<usize> = (0..l.len()).filter(|&i| l[i].len() > 10 && l[i][0] == l[i][l[i].len() - 1]).collect();
    tt.sort_by(|a, b| l[*a][0][2].partial_cmp(&l[*b][0][2]).unwrap());
    let i = tt[tt.len() / 2];
    let mut l2 = l.clone();
    let n = l2[i].len() - 1;
    let (cx, cy) = l2[i][..n].iter().fold((0.0, 0.0), |s, p| (s.0 + p[0] / n as f64, s.1 + p[1] / n as f64));
    for v in l2[i].iter_mut() {
        let (dx, dy) = (v[0] - cx, v[1] - cy);
        let d = (dx * dx + dy * dy).sqrt();
        v[0] += dx / d * 20.0;
        v[1] += dy / d * 20.0;
    }
    let r = ps_core::pit_final::dari_string(&pj, &ts(&l2)).expect("dari_string geser");
    assert!(r.vol.tot > b + 100.0, "geser keluar harus menambah volume: {} vs {}", r.vol.tot, b);
    // seluruh cincin digeser 10 m ke dalam → volume turun
    let mut l3 = l.clone();
    for v in l3[i].iter_mut() {
        let (dx, dy) = (v[0] - cx, v[1] - cy);
        let d = (dx * dx + dy * dy).sqrt();
        v[0] -= dx / d * 10.0;
        v[1] -= dy / d * 10.0;
    }
    let r3 = ps_core::pit_final::dari_string(&pj, &ts(&l3)).expect("dari_string ke dalam");
    assert!(r3.vol.tot < b - 100.0, "geser ke dalam harus mengurangi volume: {} vs {}", r3.vol.tot, b);
}
